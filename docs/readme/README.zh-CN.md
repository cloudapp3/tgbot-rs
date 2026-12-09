# tgbot-rs

[English](../../README.md) | [简体中文](./README.zh-CN.md) | [Español](./README.es.md) | [日本語](./README.ja.md)

强类型的 Telegram Bot API Rust SDK —— 即
[cloudapp3/tgbot](https://github.com/cloudapp3/tgbot)（Go）的 Rust 姊妹实现。两者由同一条
跟随官方 Bot API 文档的生成管线产出，因此两种语言始终对齐在同一 API 级别。

> **状态：** `types` / `methods` 覆盖 **Bot API 10.3**（2026 年 8 月 24 日），共
> 400 个类型、185 个方法封装，内置零落盘 RFC 7578 Multipart 上传与流式
> `getFile` 下载；`tgbot-ext` 提供优先级路由分组、中间件、有界并发分发、长轮询、
> `AckAfterEnqueue` Webhook 接入器、幂等重试装饰器及零端口离线 `MockTransport`。

## 安装

```toml
[dependencies]
tgbot-rs = { git = "https://github.com/cloudapp3/tgbot-rs", features = ["http"] }
tgbot-ext = { git = "https://github.com/cloudapp3/tgbot-rs" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

默认构建不引入任何 HTTP 栈；`http` feature 用于启用内置的 `reqwest` + rustls
传输。crates.io 发布已在计划中 —— 在那之前请按上面的方式依赖 git 仓库。

## 快速开始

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

所有生成的方法封装都汇入 [`Bot::call`]，错误映射因此保持集中。429 响应以
`Error::RateLimited` 的形式呈现并携带 Telegram 的 `retry_after`，`tgbot_ext::RetryTransport`
开箱提供幂等接口自动退避重试。

## 设计原则

与 Go SDK 一脉相承的理念，落到 Rust 惯用法上：

- **生成的核心** —— `types` / `methods` 模块由文档快照生成，绝不手工维护。
- **轻量默认构建** —— 默认不含 HTTP 栈；通过 `http` feature（`reqwest` + rustls）
  启用，或接入你自己的 [`Transport`]。
- **类型化联合** —— `ChatId` 等类型可同时解码两种 wire 形态；复杂联合映射为零遮蔽
  serde 枚举。
- **结构化错误** —— 429 响应以 `Error::RateLimited` 呈现并携带 `retry_after`，错误日志全程自动脱敏 Bot Token。
- **受治理的快照** —— 与 Go 相同的机器可读 manifest + 哈希校验，另加
  `cargo-semver-checks` 检查公共 API 漂移。

## 生产案例（Used in Production）

- **[vmbot-rs](https://github.com/cloudapp3/vmbot-rs)** —— 免进群验证码、单二进制、支持多租户公益托管的 Rust Telegram 群组反灰产/反广告机器人（Go 姊妹版：[cloudapp3/vmbot](https://github.com/cloudapp3/vmbot)）。
- **[VPSHub](https://vpshub.bestcheapvps.org)** —— 全球 VPS 实时补货推送与基于 `Bot::download_file_stream` 的零落盘跑分分享卡流式代理。
- **[KKTT News](https://kktt.net/en-US/news/)** —— 实时 AI 与算力基础设施资讯频道简报自动推送。

## 工作区布局

| 路径 | 用途 |
|---|---|
| `crates/core` | `tgbot-rs` crate：客户端、transport 接缝、Multipart、错误、手工联合类型 |
| `crates/ext` | `tgbot-ext` crate：优先级 handler 分组、中间件、有界分发、长轮询与 Webhook |
| `tools/codegen` | 消费共享 apigen IR 的 Rust 生成器 |

## 开发

```bash
cargo check --workspace
cargo test --workspace --all-features
cargo bench -p tgbot-rs   # 编解码微基准
```

## 许可证

MIT，与 [cloudapp3/tgbot](https://github.com/cloudapp3/tgbot) 一致。
与 Telegram 无隶属关系，亦未经其认可。
