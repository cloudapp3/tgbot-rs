//! Pluggable HTTP boundary between [`crate::Bot`] and the network.
//!
//! A transport receives fully encoded method invocations (either single-pass
//! UTF-8 JSON or `multipart/form-data` with collected file parts) and returns
//! the raw JSON text of the reply; envelope unwrapping and decoding stay in
//! the client layer so alternate transports stay trivially testable.

use std::collections::VecDeque;

use serde::Serialize;

use crate::error::Error;
use crate::input_file::{CollectedUpload, UPLOAD_SENTINEL_PREFIX, collect_uploads};
use crate::multipart::{MultipartFile, MultipartForm, infer_mime_type};

pub type BoxFuture<'a, T> = std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>>;

/// Wire representation of a Bot API request body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallBody {
    /// UTF-8 JSON payload (`Content-Type: application/json`).
    Json(Vec<u8>),
    /// Multipart payload (`Content-Type: multipart/form-data; boundary=...`)
    /// built automatically whenever one or more `InputFile::Bytes` are present.
    Multipart(MultipartForm),
}

/// A single encoded Bot API method invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub method: &'static str,
    pub body: CallBody,
}

impl Call {
    /// Encode `params` for wire transmission:
    /// * Requests with no [`crate::InputFile::Bytes`] take a single-pass
    ///   `serde_json::to_vec` fast path with zero intermediate `Value` tree.
    /// * Requests containing [`crate::InputFile::Bytes`] (either as top-level
    ///   parameters like `document`/`certificate` or nested inside `InputMedia`
    ///   arrays) automatically assemble a [`CallBody::Multipart`] form,
    ///   promoting top-level uploads to direct named file parts and rewriting
    ///   nested uploads to `attach://file_N`.
    pub fn new<P: Serialize>(method: &'static str, params: &P) -> Result<Self, serde_json::Error> {
        let (json_bytes, uploads) = collect_uploads(|| serde_json::to_vec(params))?;
        if uploads.is_empty() {
            return Ok(Self {
                method,
                body: CallBody::Json(json_bytes),
            });
        }
        let form = build_multipart_form(&json_bytes, uploads)?;
        Ok(Self {
            method,
            body: CallBody::Multipart(form),
        })
    }

    /// True when this invocation carries binary file uploads as `multipart/form-data`.
    pub fn is_multipart(&self) -> bool {
        matches!(self.body, CallBody::Multipart(_))
    }

    /// Borrow the underlying [`MultipartForm`] if this call is multipart.
    pub fn multipart(&self) -> Option<&MultipartForm> {
        match &self.body {
            CallBody::Multipart(form) => Some(form),
            CallBody::Json(_) => None,
        }
    }

    /// Parse a JSON call's UTF-8 payload into a `serde_json::Value` for
    /// inspection in tests or custom transports.
    pub fn body_json(&self) -> Result<serde_json::Value, Error> {
        match &self.body {
            CallBody::Json(bytes) => {
                serde_json::from_slice(bytes).map_err(|e| Error::Decode(e.to_string()))
            }
            CallBody::Multipart(_) => Err(Error::Decode(
                "call body is multipart/form-data, not application/json".into(),
            )),
        }
    }
}

fn build_multipart_form(
    json_bytes: &[u8],
    uploads: Vec<CollectedUpload>,
) -> Result<MultipartForm, serde_json::Error> {
    let root: serde_json::Value = serde_json::from_slice(json_bytes)?;
    let serde_json::Value::Object(map) = root else {
        return Err(serde::ser::Error::custom(
            "Bot API method parameters must serialize to a JSON object",
        ));
    };

    // Precompute non-colliding `file_N` attachment names for nested `attach://` references.
    let mut nested_names: Vec<String> = (0..uploads.len())
        .map(|idx| {
            let mut candidate = format!("file_{idx}");
            let mut salt = 0usize;
            while map.contains_key(&candidate) {
                salt += 1;
                candidate = format!("tgbot_file_{idx}_{salt}");
            }
            candidate
        })
        .collect();

    let mut assigned_part_names: Vec<Option<String>> = vec![None; uploads.len()];
    let mut fields = Vec::with_capacity(map.len());

    for (key, mut value) in map {
        if let serde_json::Value::String(s) = &value
            && let Some(idx) = parse_sentinel_index(s, uploads.len())
            && assigned_part_names[idx].is_none()
        {
            // Direct top-level file parameter (e.g. `photo`, `document`, `certificate`).
            assigned_part_names[idx] = Some(key);
            continue;
        }

        if value.is_null() {
            continue;
        }

        rewrite_nested_sentinels(&mut value, &nested_names, &mut assigned_part_names);
        let text = match value {
            serde_json::Value::String(s) => s,
            serde_json::Value::Number(n) => n.to_string(),
            serde_json::Value::Bool(b) => b.to_string(),
            serde_json::Value::Array(_) | serde_json::Value::Object(_) => {
                serde_json::to_string(&value)?
            }
            serde_json::Value::Null => continue,
        };
        fields.push((key, text));
    }

    let mut files = Vec::with_capacity(uploads.len());
    for (idx, upload) in uploads.into_iter().enumerate() {
        let part_name = assigned_part_names[idx]
            .take()
            .unwrap_or_else(|| std::mem::take(&mut nested_names[idx]));
        let content_type = upload
            .content_type
            .unwrap_or_else(|| infer_mime_type(&upload.filename).to_owned());
        files.push(MultipartFile {
            part_name,
            filename: upload.filename,
            content_type,
            data: upload.data,
        });
    }

    Ok(MultipartForm { fields, files })
}

fn parse_sentinel_index(text: &str, count: usize) -> Option<usize> {
    let idx = text
        .strip_prefix(UPLOAD_SENTINEL_PREFIX)?
        .parse::<usize>()
        .ok()?;
    (idx < count).then_some(idx)
}

fn rewrite_nested_sentinels(
    value: &mut serde_json::Value,
    nested_names: &[String],
    assigned: &mut [Option<String>],
) {
    match value {
        serde_json::Value::String(s) => {
            if let Some(idx) = parse_sentinel_index(s, nested_names.len()) {
                let part_name = &nested_names[idx];
                assigned[idx] = Some(part_name.clone());
                *s = format!("attach://{part_name}");
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                rewrite_nested_sentinels(item, nested_names, assigned);
            }
        }
        serde_json::Value::Object(entries) => {
            for (_, v) in entries {
                rewrite_nested_sentinels(v, nested_names, assigned);
            }
        }
        _ => {}
    }
}

/// Object-safe async chunk source backing [`FileStream`].
pub trait ChunkStream: Send {
    fn next_chunk(&mut self) -> BoxFuture<'_, Result<Option<Vec<u8>>, Error>>;
}

/// Incremental byte stream returned by [`crate::Bot::download_file_stream`],
/// enabling zero-disk file proxying without buffering entire files in RAM.
pub struct FileStream {
    inner: Box<dyn ChunkStream>,
}

impl FileStream {
    pub fn new(inner: Box<dyn ChunkStream>) -> Self {
        Self { inner }
    }

    /// Build an in-memory [`FileStream`] from pre-sliced chunks (useful for
    /// mock transports and tests).
    pub fn from_chunks(chunks: impl IntoIterator<Item = Vec<u8>>) -> Self {
        struct MemoryChunks(VecDeque<Vec<u8>>);
        impl ChunkStream for MemoryChunks {
            fn next_chunk(&mut self) -> BoxFuture<'_, Result<Option<Vec<u8>>, Error>> {
                let next = self.0.pop_front();
                Box::pin(async move { Ok(next) })
            }
        }
        Self::new(Box::new(MemoryChunks(chunks.into_iter().collect())))
    }

    /// Pull the next chunk from the download stream, or `Ok(None)` at EOF.
    pub async fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, Error> {
        self.inner.next_chunk().await
    }

    /// Drain all remaining chunks into a single contiguous `Vec<u8>`.
    pub async fn collect_bytes(mut self) -> Result<Vec<u8>, Error> {
        let mut out = Vec::new();
        while let Some(chunk) = self.next_chunk().await? {
            out.extend_from_slice(&chunk);
        }
        Ok(out)
    }
}

/// Object-safe transport seam used by [`crate::Bot`].
///
/// Manually desugared (`BoxFuture` instead of `async fn`) so the trait stays
/// object-safe for `Arc<dyn Transport>` without an async-trait dependency.
pub trait Transport: Send + Sync + 'static {
    /// Deliver a Bot API method invocation and return the raw JSON envelope.
    fn send(&self, call: &Call) -> BoxFuture<'_, Result<String, Error>>;

    /// Open a streaming download for `file_path` returned by Telegram `getFile`
    /// (`/file/bot<token>/<file_path>`).
    fn download_stream(&self, _file_path: &str) -> BoxFuture<'_, Result<FileStream, Error>> {
        Box::pin(async {
            Err(Error::Transport(
                "file download is not supported by this transport".into(),
            ))
        })
    }

    /// Download `file_path` completely into memory.
    fn download(&self, file_path: &str) -> BoxFuture<'_, Result<Vec<u8>, Error>> {
        let path = file_path.to_owned();
        Box::pin(async move {
            let stream = self.download_stream(&path).await?;
            stream.collect_bytes().await
        })
    }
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

        /// Overridable endpoint, mainly for tests, proxies, and local Bot API servers.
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

    struct HttpChunkStream {
        resp: reqwest::Response,
        token: String,
    }

    impl ChunkStream for HttpChunkStream {
        fn next_chunk(&mut self) -> BoxFuture<'_, Result<Option<Vec<u8>>, Error>> {
            Box::pin(async move {
                match self.resp.chunk().await {
                    Ok(Some(bytes)) => Ok(Some(bytes.to_vec())),
                    Ok(None) => Ok(None),
                    Err(err) => Err(Error::Transport(redact_token(
                        &err.to_string(),
                        &self.token,
                    ))),
                }
            })
        }
    }

    #[derive(serde::Deserialize)]
    struct ErrorEnvelope {
        error_code: Option<i64>,
        description: Option<String>,
        parameters: Option<ErrorParams>,
    }

    #[derive(serde::Deserialize)]
    struct ErrorParams {
        retry_after: Option<u64>,
    }

    fn parse_error_envelope(status: reqwest::StatusCode, raw: &str) -> Error {
        if let Ok(env) = serde_json::from_str::<ErrorEnvelope>(raw) {
            let code = env.error_code.unwrap_or(i64::from(status.as_u16()));
            if code == 429 {
                return Error::RateLimited {
                    retry_after: env
                        .parameters
                        .and_then(|p| p.retry_after)
                        .map(Duration::from_secs),
                };
            }
            if let Some(description) = env.description {
                return Error::Api { code, description };
            }
        }
        Error::Transport(format!("unexpected HTTP status downloading file: {status}"))
    }

    impl Transport for HttpTransport {
        fn send(&self, call: &Call) -> BoxFuture<'_, Result<String, Error>> {
            let url = format!("{}/bot{}/{}", self.endpoint, self.token, call.method);
            let req = match &call.body {
                CallBody::Json(bytes) => self
                    .client
                    .post(url)
                    .header(reqwest::header::CONTENT_TYPE, "application/json")
                    .body(bytes.clone()),
                CallBody::Multipart(form) => {
                    let (content_type, body) = form.encode();
                    self.client
                        .post(url)
                        .header(reqwest::header::CONTENT_TYPE, content_type)
                        .body(body)
                }
            };
            let fut = req.send();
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

        fn download_stream(&self, file_path: &str) -> BoxFuture<'_, Result<FileStream, Error>> {
            let clean_path = file_path.trim_start_matches('/');
            if clean_path.is_empty() {
                return Box::pin(async {
                    Err(Error::Encode("file_path must not be empty".into()))
                });
            }
            let url = format!("{}/file/bot{}/{}", self.endpoint, self.token, clean_path);
            let fut = self.client.get(url).send();
            let token = self.token.clone();
            Box::pin(async move {
                let resp = fut.await.map_err(|e| self.redact(e))?;
                let status = resp.status();
                if !status.is_success() {
                    let is_json = resp
                        .headers()
                        .get(reqwest::header::CONTENT_TYPE)
                        .and_then(|v| v.to_str().ok())
                        .is_some_and(|ct| ct.contains("json"));
                    if is_json {
                        let body = resp.text().await.map_err(|e| self.redact(e))?;
                        return Err(parse_error_envelope(status, &body));
                    }
                    return Err(Error::Transport(format!(
                        "unexpected HTTP status downloading file: {status}"
                    )));
                }
                Ok(FileStream::new(Box::new(HttpChunkStream { resp, token })))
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
            let dl = "error sending request for url (https://api.telegram.org/file/bot123:ABC/photos/file_1.png)";
            assert_eq!(
                redact_token(dl, "123:ABC"),
                "error sending request for url (https://api.telegram.org/file/bot<redacted>/photos/file_1.png)"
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
        assert!(!call.is_multipart());
        assert_eq!(call.body, CallBody::Json(b"{}".to_vec()));
        assert_eq!(call.body_json().unwrap(), serde_json::json!({}));
    }

    #[tokio::test]
    async fn file_stream_collects_all_chunks_in_order() {
        let stream = FileStream::from_chunks([b"hello ".to_vec(), b"world".to_vec()]);
        assert_eq!(stream.collect_bytes().await.unwrap(), b"hello world");
    }
}
