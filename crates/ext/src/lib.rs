//! # tgbot-ext
//!
//! Application layer on top of `tgbot-rs`, porting the Go
//! [`cloudapp3/tgbot/ext`](https://github.com/cloudapp3/tgbot/tree/master/ext)
//! package:
//!
//! * ordered / nested handler groups with global + group middleware;
//! * filters, priorities, first-match routing, propagation control;
//! * fixed-size worker pool with a bounded queue (backpressure by default);
//! * sync and enqueue-first webhook acknowledgement;
//! * long polling over `Stream`.
//!
//! ## Status: scaffold
//!
//! Seams are being established before codegen generates the core SDK; the
//! routing engine lands first, then webhook/polling drivers.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use tgbot_rs::Bot;

/// Shared state handed to every handler invocation.
pub struct Context {
    bot: Bot,
    // update: Update — arrives once generated types land
}

impl Context {
    pub fn new(bot: Bot) -> Self {
        Self { bot }
    }

    pub fn bot(&self) -> &Bot {
        &self.bot
    }
}

/// Future produced by one handler invocation.
pub type HandlerFuture<'a> = Pin<Box<dyn Future<Output = Result<(), tgbot_rs::Error>> + Send + 'a>>;

/// Object-safe handler callback (no async-trait dependency).
pub type HandlerFn = Arc<dyn for<'a> Fn(&'a Context) -> HandlerFuture<'a> + Send + Sync>;

/// Root application object owning the bot and the handler tree.
pub struct Application {
    bot: Bot,
}

impl Application {
    pub fn new(bot: Bot) -> Self {
        Self { bot }
    }

    pub fn bot(&self) -> &Bot {
        &self.bot
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tgbot_rs::{Error, Transport, transport::Call};

    /// Minimal offline transport proving the core seam works from `ext`.
    struct NullTransport;

    impl Transport for NullTransport {
        fn send(&self, _call: &Call) -> tgbot_rs::transport::BoxFuture<'_, Result<String, Error>> {
            Box::pin(async { Err(Error::Transport("offline".into())) })
        }
    }

    #[test]
    fn application_binds_bot_without_network() {
        let bot = Bot::with_transport("t", Arc::new(NullTransport));
        let app = Application::new(bot.clone());
        assert_eq!(app.bot().token(), "t");
        assert_eq!(bot.token(), "t");
    }
}
