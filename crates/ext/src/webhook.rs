//! Framework-agnostic Telegram Webhook ingestion with constant-time secret
//! header verification, body-size ceiling, and `AckAfterEnqueue` backpressure.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Semaphore;

use crate::codec::decode_webhook_update;
use crate::dispatcher::{Dispatcher, EnqueueError};
use crate::router::Application;

/// Canonical HTTP header carrying Telegram's `setWebhook.secret_token`.
pub const WEBHOOK_SECRET_HEADER: &str = "x-telegram-bot-api-secret-token";

/// Default maximum webhook JSON body accepted (`2 MiB`).
pub const DEFAULT_MAX_WEBHOOK_BODY_BYTES: usize = 2 * 1024 * 1024;

/// How a [`WebhookIngestor`] acknowledges incoming HTTP requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebhookMode {
    /// Validate secret + JSON and enqueue onto a bounded [`Dispatcher`]; return
    /// HTTP 200 immediately (or 503 if the bounded queue is full).
    AckAfterEnqueue,
    /// Run the matched handler pipeline inline before returning HTTP 200.
    Sync,
}

/// Structured HTTP-mappable error returned by [`WebhookIngestor::ingest`].
#[derive(Debug)]
pub enum WebhookError {
    /// Missing or mismatched `X-Telegram-Bot-Api-Secret-Token` (`401`).
    Unauthorized,
    /// Request body exceeded `max_body_bytes` (`413`).
    PayloadTooLarge,
    /// Malformed JSON update payload (`400`).
    InvalidJson(String),
    /// Bounded queue is full; Telegram should retry delivery (`503`).
    QueueFull,
    /// Dispatcher is shutting down (`503`).
    QueueClosed,
    /// Synchronous handler returned an error (`500`).
    Handler(tgbot_rs::Error),
}

impl WebhookError {
    /// Recommended HTTP status code for this failure.
    pub fn status_code(&self) -> u16 {
        match self {
            Self::Unauthorized => 401,
            Self::PayloadTooLarge => 413,
            Self::InvalidJson(_) => 400,
            Self::QueueFull | Self::QueueClosed => 503,
            Self::Handler(_) => 500,
        }
    }
}

impl std::fmt::Display for WebhookError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unauthorized => f.write_str("invalid or missing webhook secret token"),
            Self::PayloadTooLarge => f.write_str("webhook payload exceeds maximum body size"),
            Self::InvalidJson(msg) => write!(f, "invalid telegram update JSON: {msg}"),
            Self::QueueFull => f.write_str("update queue full"),
            Self::QueueClosed => f.write_str("update queue closed"),
            Self::Handler(err) => write!(f, "webhook handler error: {err}"),
        }
    }
}

impl std::error::Error for WebhookError {}

/// Framework-agnostic webhook request processor mountable inside `axum`, `hyper`, etc.
pub struct WebhookIngestor {
    app: Arc<Application>,
    dispatcher: Option<Dispatcher>,
    secret_token: String,
    mode: WebhookMode,
    max_body_bytes: usize,
    decode_slot: Arc<Semaphore>,
}

impl WebhookIngestor {
    /// Create a webhook ingestor. When `secret_token` is non-empty, every
    /// request must present an exact matching `X-Telegram-Bot-Api-Secret-Token`.
    pub fn new(app: Arc<Application>, secret_token: impl Into<String>, mode: WebhookMode) -> Self {
        let dispatcher = match mode {
            WebhookMode::AckAfterEnqueue => Some(Dispatcher::new(app.clone())),
            WebhookMode::Sync => None,
        };
        Self {
            app,
            dispatcher,
            secret_token: secret_token.into(),
            mode,
            max_body_bytes: DEFAULT_MAX_WEBHOOK_BODY_BYTES,
            decode_slot: Arc::new(Semaphore::new(1)),
        }
    }

    pub fn with_max_body_bytes(mut self, max_bytes: usize) -> Self {
        self.max_body_bytes = max_bytes.max(1024);
        self
    }

    pub fn mode(&self) -> WebhookMode {
        self.mode
    }

    /// Validate secret token + payload size + JSON schema, then enqueue or execute.
    pub async fn ingest(
        &self,
        provided_secret: Option<&str>,
        body: &[u8],
    ) -> Result<(), WebhookError> {
        if !self.secret_token.is_empty() {
            let Some(provided) = provided_secret else {
                return Err(WebhookError::Unauthorized);
            };
            if !constant_time_eq(self.secret_token.as_bytes(), provided.as_bytes()) {
                return Err(WebhookError::Unauthorized);
            }
        }

        if body.len() > self.max_body_bytes {
            return Err(WebhookError::PayloadTooLarge);
        }

        let permit = self
            .decode_slot
            .clone()
            .try_acquire_owned()
            .map_err(|_| WebhookError::QueueFull)?;
        let update = decode_webhook_update(body, permit)
            .await
            .map_err(WebhookError::InvalidJson)?;

        match self.mode {
            WebhookMode::AckAfterEnqueue => {
                let Some(ref dispatcher) = self.dispatcher else {
                    return Err(WebhookError::QueueClosed);
                };
                dispatcher.try_enqueue(update).map_err(|err| match err {
                    EnqueueError::Full => WebhookError::QueueFull,
                    EnqueueError::Closed => WebhookError::QueueClosed,
                })
            }
            WebhookMode::Sync => self
                .app
                .process_update_arc(update)
                .await
                .map(|_| ())
                .map_err(WebhookError::Handler),
        }
    }

    /// Gracefully drain the internal [`Dispatcher`] (if running in `AckAfterEnqueue` mode).
    pub async fn shutdown(self, grace: Duration) -> bool {
        if let Some(dispatcher) = self.dispatcher {
            dispatcher.shutdown(grace).await
        } else {
            true
        }
    }
}

/// Constant-time byte slice equality check without timing side channels on content.
pub fn constant_time_eq(expected: &[u8], provided: &[u8]) -> bool {
    if expected.len() != provided.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&a, &b) in expected.iter().zip(provided.iter()) {
        diff |= a ^ b;
    }
    diff == 0
}
