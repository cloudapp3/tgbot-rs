# Codegen (Rust emitter)

Rust side of the shared generation pipeline that drives both SDKs:

```
official docs HTML ──► apigen (Go, lives in cloudapp3/tgbot)
                          │  -ir out.json   (planned flag)
                          ▼
                    multi-language IR          api/telegram-bot-api.json
                          │                    (snapshot manifest, hash-governed)
                          ▼
             tools/codegen → crates/core/src/{types.rs,methods.rs}
```

## Contract

1. The snapshot identity (`api/telegram-bot-api.json` in the Go repo) is the
   single source of truth. Copy it into this repo once IR emission lands and
   verify its checksum in CI — Rust equivalent of Go's
   `scripts/check_generated.sh`.
2. Generated modules are named exactly `types.rs` and `methods.rs`; their
   current contents are reserved placeholders.
3. Manual types (`chat_id.rs`, `input_file.rs`, `error.rs`) are stable inputs
   referenced by generated code; changes there go through review like any
   hand-written file.
4. Public-API drift after intentional regeneration is reviewed with
   `cargo-semver-checks` (CI), mirroring Go's `cmd/apicheck`.

## Milestones

- [ ] apigen `-ir out.json` flag in the Go repo
- [ ] IR schema draft v0 committed here under `tools/codegen/ir-schema/`
- [ ] emitter: types + unions (serde `Option<T>`, untagged enums, ChatId)
- [ ] emitter: method param structs + builders + multipart uploads
- [ ] snapshot-hash check wired into CI
