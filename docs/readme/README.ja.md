# tgbot-rs

[English](../../README.md) | [简体中文](./README.zh-CN.md) | [Español](./README.es.md) | [日本語](./README.ja.md)

Rust 向けの厳密に型付けされた Telegram Bot API SDK ——
[cloudapp3/tgbot](https://github.com/cloudapp3/tgbot)（Go）の Rust 版兄弟プロジェクト。
両者は公式 Bot API ドキュメントを追跡する単一の生成パイプラインから作られるため、
両言語は常に同じ API レベルで整合します。

> **状態：** `types` / `methods` は **Bot API 10.3**（2026 年 8 月 24 日）を
> 400 型・185 個のメソッドラッパー、ゼロディスク RFC 7578 マルチパート送信、
> ストリーミング `getFile` ダウンロードでカバーします。`tgbot-ext` は優先度付き
> ハンドラーグループ、ミドルウェア、有界ディスパッチ、ロングポーリング、
> `AckAfterEnqueue` Webhook、リトライトランスポートを提供します。

## インストール

```toml
[dependencies]
tgbot-rs = { git = "https://github.com/cloudapp3/tgbot-rs", features = ["http"] }
tgbot-ext = { git = "https://github.com/cloudapp3/tgbot-rs" }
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
一元化されます。429 応答は Telegram の `retry_after` を保持した
`Error::RateLimited` として表面化し、`tgbot_ext::RetryTransport` が標準で冪等
リトライを提供します。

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

## 本番環境での採用事例

- **[vmbot-rs](https://github.com/cloudapp3/vmbot-rs)** —— キャプチャ不要・単一バイナリの Rust 製 Telegram グループ広告対策 Bot（Go 版：[cloudapp3/vmbot](https://github.com/cloudapp3/vmbot)）。
- **[VPSHub](https://vpshub.bestcheapvps.org)** —— リアルタイム VPS 在庫通知および `Bot::download_file_stream` によるゼロディスクベンチマーク画像プロキシ。
- **[KKTT News](https://kktt.net/en-US/news/)** —— AI・インフラ速報の Telegram チャンネル自動配信。

## ワークスペース構成

| パス | 目的 |
|---|---|
| `crates/core` | `tgbot-rs` クレート：クライアント、トランスポート境界、エラー、手書きユニオン |
| `crates/ext` | `tgbot-ext` クレート：優先度付きハンドラーグループ、ミドルウェア、有界ディスパッチ、ポーリング・Webhook |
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
