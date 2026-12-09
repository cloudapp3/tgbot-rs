//! Selective retry transport wrapper and offline mock transport for testing.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tgbot_rs::Error;
use tgbot_rs::transport::{BoxFuture, Call, FileStream, Transport};

/// Policy controlling automatic retries on transient transport errors and
/// HTTP 429 (`Error::RateLimited`) responses for allowlisted Bot API methods.
#[derive(Debug, Clone)]
pub struct RetryPolicy {
    pub max_attempts: usize,
    pub initial_delay: Duration,
    pub max_delay: Duration,
    pub allowed_methods: Vec<&'static str>,
}

impl RetryPolicy {
    /// Safe default preset for read-only lookups and idempotent moderation calls.
    pub fn idempotent_moderation() -> Self {
        Self {
            max_attempts: 3,
            initial_delay: Duration::from_millis(200),
            max_delay: Duration::from_secs(3),
            allowed_methods: vec![
                "getMe",
                "getChat",
                "getChatAdministrators",
                "getChatMember",
                "deleteMessage",
                "banChatMember",
                "unbanChatMember",
                "restrictChatMember",
                "banChatSenderChat",
                "unbanChatSenderChat",
            ],
        }
    }

    pub fn allows(&self, method: &str) -> bool {
        self.allowed_methods.is_empty() || self.allowed_methods.contains(&method)
    }
}

#[derive(Deserialize)]
struct RetryProbeEnvelope {
    ok: bool,
    error_code: Option<i64>,
    parameters: Option<RetryProbeParams>,
}

#[derive(Deserialize)]
struct RetryProbeParams {
    retry_after: Option<u64>,
}

/// Inspect a raw Telegram JSON envelope for 429 (`retry_after`) or 5xx API errors.
fn classify_retryable_envelope(raw: &str) -> Option<Option<Duration>> {
    let parsed: RetryProbeEnvelope = serde_json::from_str(raw).ok()?;
    if parsed.ok {
        return None;
    }
    match parsed.error_code {
        Some(429) => Some(
            parsed
                .parameters
                .and_then(|p| p.retry_after)
                .map(Duration::from_secs),
        ),
        Some(code) if (500..600).contains(&code) => Some(None),
        _ => None,
    }
}

/// [`Transport`] decorator applying [`RetryPolicy`] to outbound Bot API calls.
pub struct RetryTransport<T> {
    inner: T,
    policy: RetryPolicy,
}

impl<T: Transport> RetryTransport<T> {
    pub fn new(inner: T, policy: RetryPolicy) -> Self {
        Self { inner, policy }
    }

    pub fn idempotent_moderation(inner: T) -> Self {
        Self::new(inner, RetryPolicy::idempotent_moderation())
    }
}

impl<T: Transport> Transport for RetryTransport<T> {
    fn send(&self, call: &Call) -> BoxFuture<'_, Result<String, Error>> {
        let can_retry = self.policy.allows(call.method);
        let max_attempts = if can_retry {
            self.policy.max_attempts.max(1)
        } else {
            1
        };
        let call_owned = call.clone();

        Box::pin(async move {
            let mut delay = self.policy.initial_delay.max(Duration::from_millis(1));
            let mut attempt = 0usize;

            loop {
                attempt += 1;
                match self.inner.send(&call_owned).await {
                    Ok(raw) => {
                        if attempt < max_attempts
                            && let Some(retry_after_opt) = classify_retryable_envelope(&raw)
                        {
                            let wait = retry_after_opt.unwrap_or(delay).min(self.policy.max_delay);
                            tokio::time::sleep(wait).await;
                            delay = (delay * 2).min(self.policy.max_delay);
                            continue;
                        }
                        return Ok(raw);
                    }
                    Err(err) if attempt >= max_attempts => return Err(err),
                    Err(Error::RateLimited { retry_after }) => {
                        let wait = retry_after.unwrap_or(delay).min(self.policy.max_delay);
                        tokio::time::sleep(wait).await;
                        delay = (delay * 2).min(self.policy.max_delay);
                    }
                    Err(Error::Transport(_)) => {
                        tokio::time::sleep(delay).await;
                        delay = (delay * 2).min(self.policy.max_delay);
                    }
                    Err(other) => return Err(other),
                }
            }
        })
    }

    fn download_stream(&self, file_path: &str) -> BoxFuture<'_, Result<FileStream, Error>> {
        self.inner.download_stream(file_path)
    }
}

/// One recorded outbound Bot API invocation captured by [`MockTransport`].
#[derive(Debug, Clone, PartialEq)]
pub struct RecordedCall {
    pub method: &'static str,
    pub body: serde_json::Value,
}

type DynamicResponder = Arc<dyn Fn(&Call) -> Result<String, Error> + Send + Sync + 'static>;

/// Zero-port in-memory [`Transport`] test double for deterministic unit and E2E tests.
#[derive(Clone, Default)]
pub struct MockTransport {
    state: Arc<Mutex<MockState>>,
}

#[derive(Default)]
struct MockState {
    recorded: Vec<RecordedCall>,
    queues: HashMap<&'static str, VecDeque<Result<String, Error>>>,
    handlers: HashMap<&'static str, DynamicResponder>,
}

impl MockTransport {
    pub fn new() -> Self {
        Self::default()
    }

    /// Enqueue a successful `{"ok": true, "result": <result>}` reply for `method`.
    pub fn enqueue_ok<V: Serialize>(&self, method: &'static str, result: V) {
        let envelope = serde_json::json!({
            "ok": true,
            "result": serde_json::to_value(result).expect("serializable mock result"),
        });
        self.enqueue_raw(method, Ok(envelope.to_string()));
    }

    /// Enqueue a Telegram API error envelope (`{"ok": false, "error_code": ..., "description": ...}`).
    pub fn enqueue_api_error(&self, method: &'static str, code: i64, description: &str) {
        let envelope = serde_json::json!({
            "ok": false,
            "error_code": code,
            "description": description,
        });
        self.enqueue_raw(method, Ok(envelope.to_string()));
    }

    /// Enqueue a `429 Too Many Requests` envelope carrying `retry_after`.
    pub fn enqueue_rate_limit(&self, method: &'static str, retry_after_secs: u64) {
        let envelope = serde_json::json!({
            "ok": false,
            "error_code": 429,
            "description": "Too Many Requests",
            "parameters": { "retry_after": retry_after_secs }
        });
        self.enqueue_raw(method, Ok(envelope.to_string()));
    }

    /// Enqueue a transport-level failure (`Error::Transport(...)`).
    pub fn enqueue_transport_error(&self, method: &'static str, message: impl Into<String>) {
        self.enqueue_raw(method, Err(Error::Transport(message.into())));
    }

    pub fn enqueue_raw(&self, method: &'static str, reply: Result<String, Error>) {
        let mut guard = self.state.lock().expect("mock lock poisoned");
        guard.queues.entry(method).or_default().push_back(reply);
    }

    /// Register a dynamic fallback responder for `method` when its FIFO queue is empty.
    pub fn on_method<F>(&self, method: &'static str, responder: F)
    where
        F: Fn(&serde_json::Value) -> Result<serde_json::Value, Error> + Send + Sync + 'static,
    {
        let wrapped: DynamicResponder = Arc::new(move |call: &Call| {
            let body = call.body_json().unwrap_or(serde_json::Value::Null);
            let result = responder(&body)?;
            Ok(serde_json::json!({ "ok": true, "result": result }).to_string())
        });
        let mut guard = self.state.lock().expect("mock lock poisoned");
        guard.handlers.insert(method, wrapped);
    }

    /// Snapshot all recorded outbound calls in chronological order.
    pub fn calls(&self) -> Vec<RecordedCall> {
        let guard = self.state.lock().expect("mock lock poisoned");
        guard.recorded.clone()
    }

    /// Snapshot JSON bodies of recorded calls matching `method`.
    pub fn calls_for(&self, method: &str) -> Vec<serde_json::Value> {
        let guard = self.state.lock().expect("mock lock poisoned");
        guard
            .recorded
            .iter()
            .filter(|c| c.method == method)
            .map(|c| c.body.clone())
            .collect()
    }
}

impl Transport for MockTransport {
    fn send(&self, call: &Call) -> BoxFuture<'_, Result<String, Error>> {
        let body_val = call.body_json().unwrap_or(serde_json::Value::Null);
        let outcome = {
            let mut guard = self.state.lock().expect("mock lock poisoned");
            guard.recorded.push(RecordedCall {
                method: call.method,
                body: body_val,
            });
            if let Some(q) = guard.queues.get_mut(call.method)
                && let Some(item) = q.pop_front()
            {
                Some(item)
            } else {
                guard.handlers.get(call.method).cloned().map(|h| h(call))
            }
        };

        let method = call.method;
        Box::pin(async move {
            match outcome {
                Some(res) => res,
                None => Err(Error::Transport(format!(
                    "MockTransport: no queued reply or handler for method {method}"
                ))),
            }
        })
    }
}
