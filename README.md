# tgbot-rs

Strongly typed Telegram Bot API SDK for Rust — the Rust sibling of
[cloudapp3/tgbot](https://github.com/cloudapp3/tgbot) (Go). Both are produced
from one generation pipeline that tracks the official Bot API documentation,
so both languages stay aligned at the same API level.

> **Status: scaffolding.** The workspace layout, transport seam, and codegen
> plan below are real and compiling; generated types/methods land as the IR
> emitter comes online ([tools/codegen](tools/codegen/README.md)).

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
```

## License

MIT, matching [cloudapp3/tgbot](https://github.com/cloudapp3/tgbot).
Not affiliated with or endorsed by Telegram.
