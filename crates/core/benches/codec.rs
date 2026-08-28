//! Codec hot-path microbenchmarks: envelope decoding, untagged unions,
//! and params serialization. Run with `cargo bench -p tgbot-rs`.
//!
//! The envelope struct mirrors `unwrap_envelope` in `src/bot.rs` (kept
//! private there), so the numbers reflect the real `Bot::call` decode path.

use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use serde::Deserialize;
use tgbot_rs::methods::SendMessageParams;
use tgbot_rs::types::{MaybeInaccessibleMessage, Message};

/// Realistic bot-facing reply: entities, reply chain, an untagged union
/// (`pinned_message`), business metadata — 936 bytes on the wire.
const MESSAGE_REPLY: &str = r#"{"ok":true,"result":{
  "message_id": 4242,
  "message_thread_id": 12,
  "from": {"id": 1, "is_bot": false, "first_name": "Ada", "username": "ada", "language_code": "en"},
  "chat": {"id": -1001234567890, "title": "engine room", "type": "supergroup"},
  "date": 1758847200,
  "text": "check the new deploy pipeline — it cuts cold starts in half",
  "entities": [
    {"offset": 0, "length": 4, "type": "bold"},
    {"offset": 29, "length": 12, "type": "text_link", "url": "https://example.com/ci"}
  ],
  "reply_to_message": {
    "message_id": 4241,
    "from": {"id": 2, "is_bot": false, "first_name": "Lin"},
    "chat": {"id": -1001234567890, "title": "engine room", "type": "supergroup"},
    "date": 1758847100,
    "text": "did you see the numbers?"
  },
  "pinned_message": {
    "message_id": 4200,
    "date": 0,
    "chat": {"id": -1001234567890, "title": "engine room", "type": "supergroup"},
    "text": "readme first"
  },
  "via_bot": {"id": 7, "is_bot": true, "first_name": "ci", "username": "ci_bot"},
  "link_preview_options": {"is_disabled": true},
  "business_connection_id": "bc-1"
}}"#;

/// The `pinned_message` payload alone: a small untagged `Message` or
/// `InaccessibleMessage` union — the dominant per-value decode cost.
const PINNED_MESSAGE: &str = r#"{
  "message_id": 4200,
  "date": 0,
  "chat": {"id": -1001234567890, "title": "engine room", "type": "supergroup"},
  "text": "readme first"
}"#;

#[derive(Deserialize)]
struct Envelope<T> {
    result: Option<T>,
}

fn decode_envelope<T: serde::de::DeserializeOwned>(raw: &str) -> T {
    let envelope: Envelope<T> = serde_json::from_str(raw).expect("valid envelope");
    envelope.result.expect("result present")
}

fn bench_decode(c: &mut Criterion) {
    let mut group = c.benchmark_group("decode");
    group.throughput(Throughput::Bytes(MESSAGE_REPLY.len() as u64));

    group.bench_function("message_envelope", |b| {
        b.iter(|| decode_envelope::<Message>(black_box(MESSAGE_REPLY)))
    });

    group.throughput(Throughput::Bytes(PINNED_MESSAGE.len() as u64));
    group.bench_function("untagged_union", |b| {
        b.iter(|| {
            let value: MaybeInaccessibleMessage =
                serde_json::from_str(black_box(PINNED_MESSAGE)).unwrap();
            value
        })
    });
    group.finish();
}

fn bench_encode(c: &mut Criterion) {
    let params = SendMessageParams::new(123_456i64, "hello")
        .parse_mode("HTML")
        .disable_notification(true);

    c.bench_function("encode/send_message_params", |b| {
        // Mirrors the transport path: Call::new builds a Value tree, reqwest's
        // .json() then serializes it to string.
        b.iter(|| {
            let value = serde_json::to_value(black_box(&params)).unwrap();
            serde_json::to_string(&value).unwrap()
        })
    });
}

criterion_group!(benches, bench_decode, bench_encode);
criterion_main!(benches);
