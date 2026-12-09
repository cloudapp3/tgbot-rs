//! Client façade over a [`Transport`]: envelope unwrapping, typed decoding,
//! and streaming file downloads.

use std::sync::Arc;

use serde::{Serialize, de::DeserializeOwned};

use crate::error::Error;
use crate::transport::{Call, FileStream, Transport};

/// A bot bound to its token and one transport instance.
#[derive(Clone)]
pub struct Bot {
    token: Arc<str>,
    transport: Arc<dyn Transport>,
}

impl Bot {
    /// Build a bot using the built-in HTTPS transport (`api.telegram.org`).
    #[cfg(feature = "http")]
    pub fn new(token: &str) -> Result<Self, Error> {
        Ok(Self::with_transport(
            token,
            Arc::new(crate::transport::HttpTransport::new(token)),
        ))
    }

    /// Build a bot around a custom transport (tests, proxies, alternate stacks).
    pub fn with_transport(token: &str, transport: Arc<dyn Transport>) -> Self {
        Self {
            token: Arc::from(token),
            transport,
        }
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    /// Invoke `method` with `params`, returning the decoded `result` field.
    ///
    /// Generated method wrappers (`methods`) all funnel through here, keeping
    /// error mapping centralized. Requests carrying [`crate::InputFile::Bytes`]
    /// automatically switch from single-pass JSON to `multipart/form-data`.
    pub async fn call<P: Serialize, T: DeserializeOwned>(
        &self,
        method: &'static str,
        params: &P,
    ) -> Result<T, Error> {
        let call = Call::new(method, params).map_err(|e| Error::Encode(e.to_string()))?;
        let raw = self.transport.send(&call).await?;
        unwrap_envelope(&raw)
    }

    /// Stream a file from Telegram (`/file/bot<token>/<file_path>`) chunk by
    /// chunk using the `file_path` returned by [`Bot::get_file`].
    ///
    /// Designed for zero-disk reverse proxies and large media pipelines so
    /// callers never need to construct raw token-bearing download URLs.
    pub async fn download_file_stream(&self, file_path: &str) -> Result<FileStream, Error> {
        self.transport.download_stream(file_path).await
    }

    /// Download a file from Telegram (`/file/bot<token>/<file_path>`) into memory.
    pub async fn download_file(&self, file_path: &str) -> Result<Vec<u8>, Error> {
        self.transport.download(file_path).await
    }
}

/// Wire shape of a Bot API reply; `result` decodes straight into the
/// caller's type without an intermediate `Value` tree. `Option` fields are
/// implicitly optional in serde, which also keeps the derive free of
/// spurious `T: Default` bounds.
#[derive(serde::Deserialize)]
struct Envelope<T> {
    ok: bool,
    error_code: Option<i64>,
    description: Option<String>,
    parameters: Option<ErrorParameters>,
    result: Option<T>,
}

#[derive(serde::Deserialize)]
struct ErrorParameters {
    retry_after: Option<u64>,
}

/// Parse a Telegram reply in a single pass: check the `ok` envelope, surface
/// 429 as [`Error::RateLimited`] (carrying `retry_after`), else decode the
/// `result` field straight into `T`.
fn unwrap_envelope<T: DeserializeOwned>(raw: &str) -> Result<T, Error> {
    let envelope: Envelope<T> =
        serde_json::from_str(raw).map_err(|e| Error::Decode(e.to_string()))?;
    if !envelope.ok {
        let code = envelope.error_code.unwrap_or(-1);
        let description = envelope
            .description
            .unwrap_or_else(|| "unknown error".to_owned());
        if code == 429 {
            return Err(Error::RateLimited {
                retry_after: envelope
                    .parameters
                    .and_then(|parameters| parameters.retry_after)
                    .map(std::time::Duration::from_secs),
            });
        }
        return Err(Error::Api { code, description });
    }

    envelope
        .result
        .ok_or_else(|| Error::Decode("ok envelope without a result".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_envelope_unwraps_result() {
        let out: serde_json::Value = unwrap_envelope(r#"{"ok":true,"result":{"id":42}}"#).unwrap();
        assert_eq!(out, serde_json::json!({"id": 42}));
    }

    #[test]
    fn ok_envelope_without_result_is_a_decode_error() {
        let err: Result<serde_json::Value, _> = unwrap_envelope(r#"{"ok":true}"#);
        assert!(matches!(err, Err(Error::Decode(_))));
    }

    #[test]
    fn rate_limit_carries_retry_after() {
        let err = unwrap_envelope::<serde_json::Value>(
            r#"{"ok":false,"error_code":429,"description":"Too Many Requests",
                "parameters":{"retry_after":9}}"#,
        )
        .unwrap_err();
        assert_eq!(err.retry_after(), Some(std::time::Duration::from_secs(9)));
    }

    #[test]
    fn rate_limit_without_parameters_keeps_retry_after_unset() {
        let err = unwrap_envelope::<serde_json::Value>(
            r#"{"ok":false,"error_code":429,"description":"Too Many Requests"}"#,
        )
        .unwrap_err();
        assert!(matches!(err, Error::RateLimited { retry_after: None }));
    }

    #[test]
    fn api_error_keeps_code_and_description() {
        let err = unwrap_envelope::<serde_json::Value>(
            r#"{"ok":false,"error_code":400,"description":"chat not found"}"#,
        )
        .unwrap_err();
        assert!(matches!(err, Error::Api { code: 400, .. }));
    }
}
