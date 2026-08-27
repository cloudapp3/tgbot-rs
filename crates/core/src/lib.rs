//! # tgbot-rs
//!
//! Strongly typed Telegram Bot API SDK for Rust. The Rust sibling of
//! [`cloudapp3/tgbot`](https://github.com/cloudapp3/tgbot) (Go), sharing the
//! same code-generation pipeline and Bot API snapshot governance.
//!
//! ## Layout
//!
//! * `types` / `methods` — generated from the official docs via the shared IR
//!   (see `tools/codegen/README.md`). Reserved while the emitter is built.
//! * `chat_id`, `input_file` — hand-maintained union helpers that generated
//!   code references.
//! * `transport` — pluggable HTTP boundary; the optional built-in HTTPS
//!   transport lives behind the `http` feature so the default build stays
//!   dependency-light.
//!
//! ```no_run
//! # use tgbot_rs::Bot;
//! # async fn demo() -> Result<(), tgbot_rs::Error> {
//! let bot = Bot::new("<BOT_TOKEN>")?;
//! // Typed method wrappers (`SendMessageParams`, ...) arrive with codegen;
//! // every generated wrapper funnels through `Bot::call` below.
//! # let _ = bot;
//! # Ok(())
//! # }
//! ```

pub mod chat_id;
pub mod error;
pub mod input_file;
pub mod methods;
pub mod transport;
pub mod types;

mod bot;

pub use bot::Bot;
pub use chat_id::ChatId;
pub use error::Error;
pub use input_file::InputFile;
pub use transport::Transport;
