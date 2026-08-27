//! Client façade over a [`Transport`]: envelope unwrapping and typed decoding.

use std::sync::Arc;

use serde::{Serialize, de::DeserializeOwned};

use crate::error::Error;
use crate::transport::{Call, Transport};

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
    /// governance of retries/backoff centralized like Go's `Bot.SendMessage`.
    pub async fn call<P: Serialize, T: DeserializeOwned>(
        &self,
        method: &'static str,
        params: &P,
    ) -> Result<T, Error> {
        let raw = self.transport.send(&Call::new(method, params)).await?;
        let result = unwrap_envelope(&raw)?;
        serde_json::from_value(result).map_err(|e| Error::Decode(e.to_string()))
    }
}

/// Parse a Telegram reply: check the `ok` envelope, surface 429 as
/// [`Error::RateLimited`] (carrying `retry_after`), else return `result`.
fn unwrap_envelope(raw: &str) -> Result<serde_json::Value, Error> {
    let mut value: serde_json::Value =
        serde_json::from_str(raw).map_err(|e| Error::Decode(e.to_string()))?;

    if value.get("ok").and_then(serde_json::Value::as_bool) != Some(true) {
        let code = value
            .get("error_code")
            .and_then(serde_json::Value::as_i64)
            .unwrap_or(-1);
        let description = value
            .get("description")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("unknown error")
            .to_owned();

        if code == 429 {
            let retry_after = value
                .pointer("/parameters/retry_after")
                .and_then(serde_json::Value::as_u64)
                .map(std::time::Duration::from_secs);
            return Err(Error::RateLimited { retry_after });
        }
        return Err(Error::Api { code, description });
    }

    match value.as_object_mut() {
        Some(map) => Ok(map.remove("result").unwrap_or(serde_json::Value::Null)),
        None => Err(Error::Decode("envelope is not a JSON object".into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_envelope_unwraps_result() {
        let out = unwrap_envelope(r#"{"ok":true,"result":{"id":42}}"#).unwrap();
        assert_eq!(out, serde_json::json!({"id": 42}));
    }

    #[test]
    fn rate_limit_carries_retry_after() {
        let err = unwrap_envelope(
            r#"{"ok":false,"error_code":429,"description":"Too Many Requests",
                "parameters":{"retry_after":9}}"#,
        )
        .unwrap_err();
        assert_eq!(err.retry_after(), Some(std::time::Duration::from_secs(9)));
    }

    #[test]
    fn api_error_keeps_code_and_description() {
        let err =
            unwrap_envelope(r#"{"ok":false,"error_code":400,"description":"chat not found"}"#)
                .unwrap_err();
        assert!(matches!(err, Error::Api { code: 400, .. }));
    }
}
