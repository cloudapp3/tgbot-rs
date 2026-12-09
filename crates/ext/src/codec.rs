//! Stack-safe [`Update`] and large-payload deserialization helpers.
//!
//! Because `tgbot_rs::types::Update` and `ChatFullInfo` embed rich optional
//! Bot API structs inline, unoptimized debug builds (`opt-level = 0`) can
//! allocate >2 MiB of temporary stack slots inside `#[derive(Deserialize)]`,
//! exceeding Rust's default 2 MiB worker/test thread stack. Offloading large
//! JSON decoding onto a single persistent 16 MiB-stack decoder thread keeps
//! `crates/core` byte-compatible while making `cargo test` and debug runs
//! 100% stack-safe.

use std::sync::{Arc, OnceLock, mpsc};

use serde::{Serialize, de::DeserializeOwned};
use tgbot_rs::methods::GetUpdatesParams;
use tgbot_rs::types::Update;
use tgbot_rs::{Bot, Error};

const DECODER_STACK_BYTES: usize = 16 * 1024 * 1024;

type BoxedDecodeJob = Box<dyn FnOnce() + Send + 'static>;

fn decoder_tx() -> &'static mpsc::Sender<BoxedDecodeJob> {
    static TX: OnceLock<mpsc::Sender<BoxedDecodeJob>> = OnceLock::new();
    TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<BoxedDecodeJob>();
        std::thread::Builder::new()
            .name("tgbot-ext-decoder".into())
            .stack_size(DECODER_STACK_BYTES)
            .spawn(move || {
                while let Ok(job) = rx.recv() {
                    job();
                }
            })
            .expect("spawn 16 MiB tgbot-ext decoder thread");
        tx
    })
}

fn run_on_decoder_stack<R, F>(f: F) -> Result<R, String>
where
    R: Send + 'static,
    F: FnOnce() -> R + Send + 'static,
{
    let (reply_tx, reply_rx) = mpsc::sync_channel(1);
    let job: BoxedDecodeJob = Box::new(move || {
        let _ = reply_tx.send(f());
    });
    decoder_tx()
        .send(job)
        .map_err(|_| "tgbot-ext decoder thread terminated".to_owned())?;
    reply_rx
        .recv()
        .map_err(|_| "tgbot-ext decoder thread dropped reply".to_owned())
}

/// Stack-safely deserialize any large Bot API type `T` from a [`serde_json::Value`].
pub async fn decode_large_value_async<T>(value: serde_json::Value) -> Result<Box<T>, Error>
where
    T: DeserializeOwned + Send + 'static,
{
    let (reply_tx, reply_rx) = tokio::sync::oneshot::channel();
    let job: BoxedDecodeJob = Box::new(move || {
        let res = serde_json::from_value::<T>(value)
            .map(Box::new)
            .map_err(|e| Error::Decode(e.to_string()));
        let _ = reply_tx.send(res);
    });
    decoder_tx()
        .send(job)
        .map_err(|_| Error::Decode("tgbot-ext decoder thread terminated".into()))?;
    reply_rx
        .await
        .map_err(|_| Error::Decode("tgbot-ext decoder thread dropped reply".into()))?
}

/// Invoke a Bot API `method` returning a potentially large struct `T` (such as
/// `ChatFullInfo` or `Message`) with stack-safe JSON decoding in debug builds.
pub async fn call_stack_safe<P, T>(
    bot: &Bot,
    method: &'static str,
    params: &P,
) -> Result<Box<T>, Error>
where
    P: Serialize,
    T: DeserializeOwned + Send + 'static,
{
    let raw_val: serde_json::Value = bot.call(method, params).await?;
    decode_large_value_async(raw_val).await
}

/// Stack-safely deserialize a single [`Update`] from UTF-8 JSON bytes into [`Arc<Update>`].
pub fn decode_update_slice(bytes: &[u8]) -> Result<Arc<Update>, String> {
    let owned = bytes.to_vec();
    run_on_decoder_stack(move || {
        serde_json::from_slice::<Update>(&owned)
            .map(Arc::new)
            .map_err(|e| e.to_string())
    })?
}

/// Decode a webhook body without blocking the async executor. Keep the permit
/// in the decoder job so cancelled HTTP requests still count until decoded.
pub(crate) async fn decode_webhook_update(
    bytes: &[u8],
    permit: tokio::sync::OwnedSemaphorePermit,
) -> Result<Arc<Update>, String> {
    let owned = bytes.to_vec();
    let (reply_tx, reply_rx) = tokio::sync::oneshot::channel();
    decoder_tx()
        .send(Box::new(move || {
            let result = serde_json::from_slice::<Update>(&owned)
                .map(Arc::new)
                .map_err(|e| e.to_string());
            drop(permit);
            let _ = reply_tx.send(result);
        }))
        .map_err(|_| "tgbot-ext decoder thread terminated".to_owned())?;
    reply_rx
        .await
        .map_err(|_| "tgbot-ext decoder thread dropped reply".to_owned())?
}

/// Stack-safely deserialize a [`serde_json::Value`] into [`Arc<Update>`].
pub fn decode_update_value(value: &serde_json::Value) -> Result<Arc<Update>, String> {
    let cloned = value.clone();
    run_on_decoder_stack(move || {
        serde_json::from_value::<Update>(cloned)
            .map(Arc::new)
            .map_err(|e| e.to_string())
    })?
}

/// Invoke `getUpdates` through `bot` and decode each [`Update`] on the 16 MiB decoder stack.
pub(crate) async fn call_get_updates_arc(
    bot: &Bot,
    params: &GetUpdatesParams,
) -> Result<Vec<Arc<Update>>, Error> {
    let raw_items: Vec<serde_json::Value> = bot.call("getUpdates", params).await?;
    if raw_items.is_empty() {
        return Ok(Vec::new());
    }
    let (reply_tx, reply_rx) = tokio::sync::oneshot::channel();
    let job: BoxedDecodeJob = Box::new(move || {
        let mut out = Vec::with_capacity(raw_items.len());
        let mut err = None;
        for val in raw_items {
            match serde_json::from_value::<Update>(val) {
                Ok(u) => out.push(Arc::new(u)),
                Err(e) => {
                    err = Some(Error::Decode(e.to_string()));
                    break;
                }
            }
        }
        let _ = reply_tx.send(match err {
            Some(e) => Err(e),
            None => Ok(out),
        });
    });
    decoder_tx()
        .send(job)
        .map_err(|_| Error::Decode("tgbot-ext decoder thread terminated".into()))?;
    reply_rx
        .await
        .map_err(|_| Error::Decode("tgbot-ext decoder thread dropped reply".into()))?
}
