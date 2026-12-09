//! Priority-ordered handler groups, middleware chains, and [`Application`].

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use tgbot_rs::Bot;
use tgbot_rs::types::Update;

use crate::context::{Context, Outcome};
use crate::filter::{FilterBox, filters};

/// Boxed `'static` future produced by handlers and middleware.
pub type HandlerFuture = Pin<Box<dyn Future<Output = Result<Outcome, tgbot_rs::Error>> + Send>>;

/// Object-safe async handler taking an [`Arc<Context>`].
pub type HandlerFn = Arc<dyn Fn(Arc<Context>) -> HandlerFuture + Send + Sync>;

/// Convert an async closure `Fn(Arc<Context>) -> Future` into a [`HandlerFn`].
pub fn handler_fn<F, Fut>(f: F) -> HandlerFn
where
    F: Fn(Arc<Context>) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<Outcome, tgbot_rs::Error>> + Send + 'static,
{
    Arc::new(move |ctx: Arc<Context>| Box::pin(f(ctx)))
}

/// Continuation passed to middleware to invoke the remainder of the chain.
#[derive(Clone)]
pub struct Next {
    inner: HandlerFn,
}

impl Next {
    pub(crate) fn new(inner: HandlerFn) -> Self {
        Self { inner }
    }

    pub async fn run(self, ctx: Arc<Context>) -> Result<Outcome, tgbot_rs::Error> {
        (self.inner)(ctx).await
    }
}

/// Object-safe middleware wrapping a handler or group execution.
pub type MiddlewareFn = Arc<dyn Fn(Arc<Context>, Next) -> HandlerFuture + Send + Sync>;

/// Convert an async closure `Fn(Arc<Context>, Next) -> Future` into a [`MiddlewareFn`].
pub fn middleware_fn<F, Fut>(f: F) -> MiddlewareFn
where
    F: Fn(Arc<Context>, Next) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<Outcome, tgbot_rs::Error>> + Send + 'static,
{
    Arc::new(move |ctx: Arc<Context>, next: Next| Box::pin(f(ctx, next)))
}

/// Error observer notified whenever a handler times out, panics, or returns `Err`.
pub type ErrorHook = Arc<dyn Fn(Option<&Context>, &str) + Send + Sync>;

#[derive(Clone)]
struct Route {
    filter: FilterBox,
    handler: HandlerFn,
}

/// A priority-ordered group of handlers sharing a group-level filter and middleware.
#[derive(Clone)]
pub struct Group {
    priority: i32,
    order: usize,
    filter: FilterBox,
    middlewares: Vec<MiddlewareFn>,
    routes: Vec<Route>,
}

impl Group {
    pub fn new(priority: i32, filter: impl Into<FilterBox>) -> Self {
        Self {
            priority,
            order: 0,
            filter: filter.into(),
            middlewares: Vec::new(),
            routes: Vec::new(),
        }
    }

    pub fn priority(&self) -> i32 {
        self.priority
    }

    /// Attach a group-scoped middleware executed around each matched handler in this group.
    pub fn with_middleware(mut self, mw: MiddlewareFn) -> Self {
        self.middlewares.push(mw);
        self
    }

    /// Add a pre-boxed handler with a filter predicate.
    pub fn add_raw_handler(
        &mut self,
        filter: impl Into<FilterBox>,
        handler: HandlerFn,
    ) -> &mut Self {
        self.routes.push(Route {
            filter: filter.into(),
            handler,
        });
        self
    }

    /// Add an async closure handler with a filter predicate.
    pub fn add_handler<F, Fut>(&mut self, filter: impl Into<FilterBox>, f: F) -> &mut Self
    where
        F: Fn(Arc<Context>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Outcome, tgbot_rs::Error>> + Send + 'static,
    {
        self.add_raw_handler(filter, handler_fn(f))
    }
}

/// Builder for configuring an [`Application`].
pub struct ApplicationBuilder {
    bot: Bot,
    max_concurrent_updates: usize,
    queue_size: usize,
    handler_timeout: Duration,
    middlewares: Vec<MiddlewareFn>,
    groups: Vec<Group>,
    on_error: Option<ErrorHook>,
}

impl ApplicationBuilder {
    pub fn new(bot: Bot) -> Self {
        Self {
            bot,
            max_concurrent_updates: 16,
            queue_size: 256,
            handler_timeout: Duration::from_secs(30),
            middlewares: Vec::new(),
            groups: Vec::new(),
            on_error: None,
        }
    }

    pub fn max_concurrent_updates(mut self, workers: usize) -> Self {
        self.max_concurrent_updates = workers.max(1);
        self
    }

    pub fn queue_size(mut self, size: usize) -> Self {
        self.queue_size = size.max(1);
        self
    }

    pub fn handler_timeout(mut self, timeout: Duration) -> Self {
        self.handler_timeout = timeout;
        self
    }

    pub fn middleware(mut self, mw: MiddlewareFn) -> Self {
        self.middlewares.push(mw);
        self
    }

    pub fn on_error<F>(mut self, hook: F) -> Self
    where
        F: Fn(Option<&Context>, &str) + Send + Sync + 'static,
    {
        self.on_error = Some(Arc::new(hook));
        self
    }

    /// Register a priority-ordered handler group (`lower priority` runs earlier, e.g. `-20` before `0`).
    pub fn group<C>(mut self, priority: i32, filter: impl Into<FilterBox>, configure: C) -> Self
    where
        C: FnOnce(&mut Group),
    {
        let mut g = Group::new(priority, filter);
        g.order = self.groups.len();
        configure(&mut g);
        self.groups.push(g);
        self
    }

    /// Convenience shortcut to register a single handler in its own group at `priority`.
    pub fn handler<F, Fut>(self, priority: i32, filter: impl Into<FilterBox>, f: F) -> Self
    where
        F: Fn(Arc<Context>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Outcome, tgbot_rs::Error>> + Send + 'static,
    {
        self.group(priority, filters::all(), |g| {
            g.add_handler(filter, f);
        })
    }

    pub fn build(mut self) -> Application {
        self.groups.sort_by(|a, b| {
            a.priority
                .cmp(&b.priority)
                .then_with(|| a.order.cmp(&b.order))
        });
        Application {
            bot: self.bot,
            max_concurrent_updates: self.max_concurrent_updates,
            queue_size: self.queue_size,
            handler_timeout: self.handler_timeout,
            middlewares: self.middlewares,
            groups: self.groups,
            on_error: self.on_error,
        }
    }
}

/// Root application owning the [`Bot`], routing tree, middleware, and concurrency limits.
pub struct Application {
    bot: Bot,
    max_concurrent_updates: usize,
    queue_size: usize,
    handler_timeout: Duration,
    middlewares: Vec<MiddlewareFn>,
    groups: Vec<Group>,
    on_error: Option<ErrorHook>,
}

impl Application {
    /// Construct a default [`Application`] with no registered routes.
    pub fn new(bot: Bot) -> Self {
        ApplicationBuilder::new(bot).build()
    }

    /// Start configuring an [`Application`] via [`ApplicationBuilder`].
    pub fn builder(bot: Bot) -> ApplicationBuilder {
        ApplicationBuilder::new(bot)
    }

    pub fn bot(&self) -> &Bot {
        &self.bot
    }

    pub fn max_concurrent_updates(&self) -> usize {
        self.max_concurrent_updates
    }

    pub fn queue_size(&self) -> usize {
        self.queue_size
    }

    pub fn handler_timeout(&self) -> Duration {
        self.handler_timeout
    }

    pub(crate) fn report_error(&self, ctx: Option<&Context>, message: &str) {
        if let Some(hook) = self.on_error.as_ref() {
            hook(ctx, message);
        }
    }

    /// Dispatch one heap-allocated [`Update`] (`Arc<Update>` or `Box<Update>`)
    /// through priority-ordered groups, middlewares, and handler timeout enforcement.
    ///
    /// Keeping `Update` behind `Arc` avoids placing the large Bot API `Update`
    /// struct directly inside async state-machine frames in unoptimized builds.
    pub fn process_update(
        &self,
        update: impl Into<Arc<Update>>,
    ) -> Pin<Box<dyn Future<Output = Result<Outcome, tgbot_rs::Error>> + Send + '_>> {
        let update_arc: Arc<Update> = update.into();
        Box::pin(self.process_update_arc(update_arc))
    }

    pub(crate) async fn process_update_arc(
        &self,
        update: Arc<Update>,
    ) -> Result<Outcome, tgbot_rs::Error> {
        let ctx = Arc::new(Context::new(self.bot.clone(), update));
        let fut = self.execute_groups(ctx.clone());
        let outcome = if self.handler_timeout.is_zero() {
            fut.await
        } else {
            match tokio::time::timeout(self.handler_timeout, fut).await {
                Ok(res) => res,
                Err(_) => Err(tgbot_rs::Error::Transport(format!(
                    "handler timed out after {:?}",
                    self.handler_timeout
                ))),
            }
        };

        if let Err(ref err) = outcome {
            self.report_error(Some(&ctx), &err.to_string());
        }
        outcome
    }

    async fn execute_groups(&self, ctx: Arc<Context>) -> Result<Outcome, tgbot_rs::Error> {
        for group in &self.groups {
            if !group.filter.matches(&ctx) {
                continue;
            }
            for route in &group.routes {
                if !route.filter.matches(&ctx) {
                    continue;
                }
                let chain =
                    wrap_middlewares(route.handler.clone(), &self.middlewares, &group.middlewares);
                match (chain)(ctx.clone()).await? {
                    Outcome::Stop => return Ok(Outcome::Stop),
                    Outcome::Continue => continue,
                }
            }
        }
        Ok(Outcome::Continue)
    }
}

fn wrap_middlewares(
    terminal: HandlerFn,
    global_mws: &[MiddlewareFn],
    group_mws: &[MiddlewareFn],
) -> HandlerFn {
    let mut current = terminal;
    for mw in group_mws.iter().rev().chain(global_mws.iter().rev()) {
        let mw = mw.clone();
        let next_fn = current;
        current = Arc::new(move |ctx: Arc<Context>| {
            let mw = mw.clone();
            let next = Next::new(next_fn.clone());
            Box::pin(async move { (mw)(ctx, next).await })
        });
    }
    current
}
