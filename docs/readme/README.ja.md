# tgbot-rs

[English](../../README.md) | [简体中文](./README.zh-CN.md) | [Español](./README.es.md) | [日本語](./README.ja.md)

Rust 向けの厳密に型付けされた Telegram Bot API SDK ——
[cloudapp3/tgbot](https://github.com/cloudapp3/tgbot)（Go）の Rust 版兄弟プロジェクト。
両者は公式 Bot API ドキュメントを追跡する単一の生成パイプラインから作られるため、
両言語は常に同じ API レベルで整合します。

> **状態：** 生成コアはコンパイルが通ります —— `types` / `methods` は
> **Bot API 10.3**（2026 年 8 月 24 日）を 400 型・185 個のメソッドラッパーで
> カバーします。`tgbot-ext`（ハンドラーグループ、ミドルウェア、有界
> ディスパッチ）はまだスキャフォールドです。

## インストール

```toml
[dependencies]
tgbot-rs = { git = "https://github.com/cloudapp3/tgbot-rs", features = ["http"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

デフォルトビルドは HTTP スタックを一切含みません。`http` フィーチャーで内蔵の
`reqwest` + rustls トランスポートを有効にできます。crates.io への公開は予定中
です —— それまでは上記のとおり git リポジトリに依存してください。

## クイックスタート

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

生成されたすべてのメソッドラッパーは [`Bot::call`] に集約され、エラーマッピングは
一元化されます。リトライ方針は呼び出し側に委ねられています。429 応答は Telegram の
`retry_after` を保持した `Error::RateLimited` として表面化するため、いつ・何回
リトライするかは利用者が決められます（将来の `tgbot-ext` ミドルウェアで標準提供
予定です）。

## 設計原則

Go SDK と同じ思想を Rust の流儀に翻訳したもの：

- **生成コア** —— `types` / `methods` モジュールはドキュメントのスナップショット
  から生成され、手作業では保守しない。
- **軽量なデフォルトビルド** —— デフォルトでは HTTP スタックなし。`http`
  フィーチャー（`reqwest` + rustls）で有効化するか、独自の [`Transport`] を接続。
- **型付きユニオン** —— `ChatId` などは両方のワイヤ形式をデコード。複雑な
  ユニオンは serde enum にマッピング。
- **構造化エラー** —— 429 応答は Telegram の `retry_after` を保持した
  `Error::RateLimited` として表面化。
- **ガバンスされたスナップショット** —— Go と同じ機械可読マニフェスト + ハッシュ
  検査に加え、公開 API のドリフトを `cargo-semver-checks` で検査。

## ワークスペース構成

| パス | 目的 |
|---|---|
| `crates/core` | `tgbot-rs` クレート：クライアント、トランスポート境界、エラー、手書きユニオン |
| `crates/ext` | `tgbot-ext` クレート：ハンドラーグループ、ミドルウェア、有界ディスパッチ |
| `tools/codegen` | 共有 apigen IR を消費する Rust エミッタ |

## 開発

```bash
cargo check --workspace
cargo test --workspace --all-features
cargo bench -p tgbot-rs   # コーデック・マイクロベンチマーク
```

## ライセンス

MIT。[cloudapp3/tgbot](https://github.com/cloudapp3/tgbot) と同じ。
Telegram とは提携関係にも承認関係にもありません。
