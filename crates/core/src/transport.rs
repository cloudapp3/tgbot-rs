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
#[derive(Debug, Clone)]
pub struct Call {
    pub method: &'static str,
    /// Parameters serialized as JSON. Multipart uploads will extend this into
    /// an enum once `InputFile::Bytes` serialization lands.
    pub body: serde_json::Value,
}

impl Call {
    pub fn new<P: Serialize>(method: &'static str, params: &P) -> Self {
        Self {
            method,
            body: serde_json::to_value(params).unwrap_or(serde_json::Value::Null),
        }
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
    use super::*;

    /// Built-in HTTPS transport backed by `reqwest` + rustls.
    pub struct HttpTransport {
        endpoint: String,
        token: String,
        client: reqwest::Client,
    }

    impl HttpTransport {
        /// Transport pointed at `https://api.telegram.org` for one bot token.
        pub fn new(token: &str) -> Self {
            Self::with_endpoint("https://api.telegram.org", token)
        }

        /// Overridable endpoint, mainly for tests and proxies.
        pub fn with_endpoint(endpoint: &str, token: &str) -> Self {
            Self {
                endpoint: endpoint.trim_end_matches('/').to_owned(),
                token: token.to_owned(),
                client: reqwest::Client::new(),
            }
        }
    }

    impl Transport for HttpTransport {
        fn send(&self, call: &Call) -> BoxFuture<'_, Result<String, Error>> {
            let url = format!("{}/bot{}/{}", self.endpoint, self.token, call.method);
            let fut = self.client.post(url).json(&call.body).send();
            Box::pin(async move {
                let resp = fut.await.map_err(|e| Error::Transport(e.to_string()))?;
                resp.text()
                    .await
                    .map_err(|e| Error::Transport(e.to_string()))
            })
        }
    }
}

#[cfg(feature = "http")]
pub use http_impl::HttpTransport;
