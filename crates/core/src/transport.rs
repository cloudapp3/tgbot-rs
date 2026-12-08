//! Pluggable HTTP boundary between [`crate::Bot`] and the network.
//!
//! A transport receives fully encoded method invocations and returns the raw
//! JSON text of the reply; envelope unwrapping and decoding stay in the client
//! layer so alternate transports stay trivially testable. One transport serves
//! exactly one bot: it owns that bot's token.

use serde::Serialize;

use crate::error::Error;

pub type BoxFuture<'a, T> = std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>>;

/// A single JSON-encoded method invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub method: &'static str,
    /// Parameters serialized directly to UTF-8 JSON bytes in a single pass.
    /// Multipart uploads will extend this into an enum once `InputFile::Bytes`
    /// serialization lands.
    pub body: Vec<u8>,
}

impl Call {
    /// JSON-encode `params` in one pass without building an intermediate
    /// `serde_json::Value` tree. Encoding failures (e.g. `InputFile::Bytes` in
    /// a JSON-only request) surface here instead of silently degrading the
    /// request body.
    pub fn new<P: Serialize>(method: &'static str, params: &P) -> Result<Self, serde_json::Error> {
        Ok(Self {
            method,
            body: serde_json::to_vec(params)?,
        })
    }

    /// Parse the serialized UTF-8 JSON payload into a `serde_json::Value` for
    /// inspection in tests or custom transports.
    pub fn body_json(&self) -> Result<serde_json::Value, serde_json::Error> {
        serde_json::from_slice(&self.body)
    }
}

/// Object-safe transport seam used by `Bot`.
///
/// Manually desugared (`BoxFuture` instead of `async fn`) so the trait stays
/// object-safe for `Arc<dyn Transport>` without an async-trait dependency.
pub trait Transport: Send + Sync + 'static {
    fn send(&self, call: &Call) -> BoxFuture<'_, Result<String, Error>>;
}

#[cfg(feature = "http")]
mod http_impl {
    use std::time::Duration;

    use super::*;

    /// Built-in HTTPS transport backed by `reqwest` + rustls.
    pub struct HttpTransport {
        endpoint: String,
        token: String,
        client: reqwest::Client,
    }

    /// Connect and per-request ceilings for the default client; upload-heavy
    /// bots can pass their own client via [`HttpTransport::with_client`].
    const DEFAULT_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
    const DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_secs(60);

    impl HttpTransport {
        /// Transport pointed at `https://api.telegram.org` for one bot token.
        pub fn new(token: &str) -> Self {
            Self::with_endpoint("https://api.telegram.org", token)
        }

        /// Overridable endpoint, mainly for tests and proxies.
        pub fn with_endpoint(endpoint: &str, token: &str) -> Self {
            Self::with_client(endpoint, token, default_client())
        }

        /// Full control over the underlying client (timeouts, proxies, pool
        /// limits). The token is still owned here for URL construction.
        pub fn with_client(endpoint: &str, token: &str, client: reqwest::Client) -> Self {
            Self {
                endpoint: endpoint.trim_end_matches('/').to_owned(),
                token: token.to_owned(),
                client,
            }
        }

        /// Errors must never echo the URL: reqwest embeds it (token
        /// included) in its `Display` output.
        fn redact(&self, err: reqwest::Error) -> Error {
            Error::Transport(redact_token(&err.to_string(), &self.token))
        }
    }

    fn default_client() -> reqwest::Client {
        reqwest::Client::builder()
            .connect_timeout(DEFAULT_CONNECT_TIMEOUT)
            .timeout(DEFAULT_REQUEST_TIMEOUT)
            .build()
            .expect("default client configuration is valid")
    }

    fn redact_token(text: &str, token: &str) -> String {
        if token.is_empty() {
            return text.to_owned();
        }
        text.replace(token, "<redacted>")
    }

    impl Transport for HttpTransport {
        fn send(&self, call: &Call) -> BoxFuture<'_, Result<String, Error>> {
            let url = format!("{}/bot{}/{}", self.endpoint, self.token, call.method);
            let fut = self
                .client
                .post(url)
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(call.body.clone())
                .send();
            Box::pin(async move {
                let resp = fut.await.map_err(|e| self.redact(e))?;
                // Bot API errors (4xx, including 429) arrive as JSON envelopes
                // the client layer decodes; only non-JSON bodies (LBs,
                // captchas, proxies) and server-side failures are treated as
                // transport-level problems here.
                let status = resp.status();
                let is_json = resp
                    .headers()
                    .get(reqwest::header::CONTENT_TYPE)
                    .and_then(|value| value.to_str().ok())
                    .is_some_and(|content_type| content_type.contains("json"));
                if status.is_server_error() || (!status.is_success() && !is_json) {
                    return Err(Error::Transport(format!(
                        "unexpected non-JSON HTTP reply: {status}"
                    )));
                }
                resp.text().await.map_err(|e| self.redact(e))
            })
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn token_is_redacted_from_error_text() {
            let text = "error sending request for url (https://api.telegram.org/bot123:ABC/getMe)";
            assert_eq!(
                redact_token(text, "123:ABC"),
                "error sending request for url (https://api.telegram.org/bot<redacted>/getMe)"
            );
            // Empty tokens must not produce a pathological global replace.
            assert_eq!(redact_token("unchanged", ""), "unchanged");
        }
    }
}

#[cfg(feature = "http")]
pub use http_impl::HttpTransport;

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Serialize)]
    struct Empty {}

    #[test]
    fn call_new_encodes_utf8_json_bytes_in_one_pass() {
        let call = Call::new("getMe", &Empty {}).unwrap();
        assert_eq!(call.method, "getMe");
        assert_eq!(call.body, b"{}");
        assert_eq!(call.body_json().unwrap(), serde_json::json!({}));
    }
}
