//! # tgbot-rs
//!
//! Strongly typed Telegram Bot API SDK for Rust. The Rust sibling of
//! [`cloudapp3/tgbot`](https://github.com/cloudapp3/tgbot) (Go), sharing the
//! same code-generation pipeline and Bot API snapshot governance.
//!
//! ## Layout
//!
//! * `types` / `methods` — generated from the official docs via the shared IR
//!   (see `tools/codegen/README.md`); regenerate, never hand-edit.
//! * `chat_id`, `input_file`, `multipart` — hand-maintained union helpers and
//!   RFC 7578 multipart framing referenced by generated code and transports.
//! * `transport` — pluggable HTTP boundary (JSON, multipart uploads, and
//!   streaming `getFile` downloads); the optional built-in HTTPS transport
//!   lives behind the `http` feature so the default build stays dependency-light.
//!
//! ```no_run
//! # #[cfg(feature = "http")]
//! # #[allow(dead_code)]
//! # async fn demo() -> Result<(), tgbot_rs::Error> {
//! # use tgbot_rs::Bot;
//! let bot = Bot::new("<BOT_TOKEN>")?;
//! let me = bot.get_me(&Default::default()).await?;
//! # let _ = me;
//! # Ok(())
//! # }
//! ```
//!
//! The example above uses the built-in HTTPS transport (`http` feature);
//! without it, build a [`Bot`] around your own [`Transport`] with
//! [`Bot::with_transport`].

pub mod chat_id;
pub mod error;
pub mod input_file;
pub mod methods;
pub mod multipart;
pub mod transport;
pub mod types;

mod bot;

pub use bot::Bot;
pub use chat_id::ChatId;
pub use error::Error;
pub use input_file::InputFile;
pub use multipart::{MultipartFile, MultipartForm};
pub use transport::{CallBody, FileStream, Transport};
