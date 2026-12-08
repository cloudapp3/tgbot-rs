# tgbot-rs

[English](./README.md) | [简体中文](./docs/readme/README.zh-CN.md) | [Español](./docs/readme/README.es.md) | [日本語](./docs/readme/README.ja.md)

Strongly typed Telegram Bot API SDK for Rust — the Rust sibling of
[cloudapp3/tgbot](https://github.com/cloudapp3/tgbot) (Go). Both are produced
from one generation pipeline that tracks the official Bot API documentation,
so both languages stay aligned at the same API level.

> **Status:** the generated core compiles — `types` / `methods` cover
> **Bot API 10.3** (August 24, 2026) with 400 types and 185 method wrappers.
> `tgbot-ext` (handler groups, middleware, bounded dispatch) is still
> scaffolding.

## Install

```toml
[dependencies]
tgbot-rs = { git = "https://github.com/cloudapp3/tgbot-rs", features = ["http"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

The default build pulls in no HTTP stack; the `http` feature opts into the
built-in `reqwest` + rustls transport. A crates.io release is planned — until
then, depend on the git repository as above.

## Quick start

```rust
use tgbot_rs::methods::SendMessageParams;
use tgbot_rs::{Bot, ChatId};

#[tokio::main]
async fn main() -> Result<(), tgbot_rs::Error> {
    let bot = Bot::new("BOT_TOKEN")?;

    let me = bot.get_me(&Default::default()).await?;
    println!("hello, I am {}", me.first_name);

    bot.send_message(&SendMessageParams::new(ChatId::from(123_456i64), "Hello!"))
        .await?;
    Ok(())
}
```

Every generated wrapper funnels through [`Bot::call`], keeping error mapping
centralized. Retry policy stays with the caller: 429 answers surface as
`Error::RateLimited` carrying Telegram's `retry_after`, so you decide when and
how often to retry (a future `tgbot-ext` middleware will offer one out of the
box).

## Design principles

Same ethos as the Go SDK, translated to Rust idioms:

- **Generated core** — `types` / `methods` modules are emitted from the docs
  snapshot, never hand-maintained.
- **Light default build** — no HTTP stack by default; opt in via the `http`
  feature (`reqwest` + rustls), or plug your own [`Transport`].
- **Typed unions** — `ChatId` and friends decode both wire shapes; complex
  unions map to serde enums.
- **Structured errors** — 429 answers surface as `Error::RateLimited` carrying
  Telegram's `retry_after`.
- **Governed snapshots** — same machine-readable manifest + hash checks as Go,
  plus `cargo-semver-checks` for public-API drift.

## Workspace layout

| Path | Purpose |
|---|---|
| `crates/core` | `tgbot-rs` crate: client, transport seam, errors, manual unions |
| `crates/ext` | `tgbot-ext` crate: handler groups, middleware, bounded dispatch |
| `tools/codegen` | Rust emitter consuming the shared apigen IR |

## Development

```bash
cargo check --workspace
cargo test --workspace --all-features
cargo bench -p tgbot-rs   # codec microbenchmarks
```

## License

MIT, matching [cloudapp3/tgbot](https://github.com/cloudapp3/tgbot).
Not affiliated with or endorsed by Telegram.
