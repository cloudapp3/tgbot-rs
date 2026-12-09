//! Composable synchronous predicates for routing [`Context`] updates.

use std::sync::Arc;

use crate::context::{Context, UpdateKind};

/// Predicate deciding whether a group or handler matches an incoming [`Context`].
pub trait Filter: Send + Sync + 'static {
    fn matches(&self, ctx: &Context) -> bool;
}

impl<F> Filter for F
where
    F: Fn(&Context) -> bool + Send + Sync + 'static,
{
    fn matches(&self, ctx: &Context) -> bool {
        (self)(ctx)
    }
}

/// Cloneable boxed filter supporting `.and(...)`, `.or(...)`, and `.not()` combinators.
#[derive(Clone)]
pub struct FilterBox(Arc<dyn Filter>);

impl FilterBox {
    pub fn new(filter: impl Filter) -> Self {
        Self(Arc::new(filter))
    }

    pub fn matches(&self, ctx: &Context) -> bool {
        self.0.matches(ctx)
    }

    pub fn and(self, other: impl Into<FilterBox>) -> Self {
        let rhs = other.into();
        Self::new(move |ctx: &Context| self.matches(ctx) && rhs.matches(ctx))
    }

    pub fn or(self, other: impl Into<FilterBox>) -> Self {
        let rhs = other.into();
        Self::new(move |ctx: &Context| self.matches(ctx) || rhs.matches(ctx))
    }

    #[allow(clippy::should_implement_trait)]
    pub fn not(self) -> Self {
        Self::new(move |ctx: &Context| !self.matches(ctx))
    }
}

impl Filter for FilterBox {
    fn matches(&self, ctx: &Context) -> bool {
        self.0.matches(ctx)
    }
}

impl<F> From<F> for FilterBox
where
    F: Fn(&Context) -> bool + Send + Sync + 'static,
{
    fn from(f: F) -> Self {
        FilterBox::new(f)
    }
}

/// Built-in filter constructors covering common Telegram update shapes.
pub mod filters {
    use super::{FilterBox, UpdateKind};
    use crate::context::Context;

    /// Matches every update unconditionally.
    pub fn all() -> FilterBox {
        FilterBox::new(|_: &Context| true)
    }

    /// Matches a single [`UpdateKind`].
    pub fn kind(expected: UpdateKind) -> FilterBox {
        FilterBox::new(move |ctx: &Context| ctx.kind() == expected)
    }

    /// Matches any update whose [`UpdateKind`] is in `allowed`.
    pub fn kinds(allowed: impl Into<Vec<UpdateKind>>) -> FilterBox {
        let list = allowed.into();
        FilterBox::new(move |ctx: &Context| list.contains(&ctx.kind()))
    }

    /// Matches fresh `message` and `edited_message` updates.
    pub fn messages() -> FilterBox {
        kinds(vec![UpdateKind::Message, UpdateKind::EditedMessage])
    }

    /// Matches any message starting with a valid `/command`.
    pub fn any_command() -> FilterBox {
        FilterBox::new(|ctx: &Context| ctx.command().is_some())
    }

    /// Matches a specific `/command` (case-insensitive), optionally verifying `@bot_username`.
    pub fn command(name: impl Into<String>) -> FilterBox {
        let target = name.into();
        let clean = target.trim_start_matches('/').to_ascii_lowercase();
        FilterBox::new(move |ctx: &Context| {
            ctx.command()
                .is_some_and(|cmd| cmd.name.eq_ignore_ascii_case(&clean))
        })
    }

    /// Matches `callback_query` updates.
    pub fn callback_query() -> FilterBox {
        kind(UpdateKind::CallbackQuery)
    }

    /// Matches `callback_query` updates whose `data` begins with `prefix`.
    pub fn callback_prefix(prefix: impl Into<String>) -> FilterBox {
        let prefix = prefix.into();
        FilterBox::new(move |ctx: &Context| {
            ctx.callback_data()
                .is_some_and(|data| data.starts_with(&prefix))
        })
    }

    /// Matches updates whose `effective_chat().type` is in `allowed_types`.
    pub fn chat_types<I, S>(allowed_types: I) -> FilterBox
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let types: Vec<String> = allowed_types.into_iter().map(Into::into).collect();
        FilterBox::new(move |ctx: &Context| {
            ctx.effective_chat()
                .is_some_and(|chat| types.iter().any(|t| t == &chat.r#type))
        })
    }

    /// Matches updates in `"private"` chats.
    pub fn private_chat() -> FilterBox {
        chat_types(["private"])
    }

    /// Matches updates in `"group"` or `"supergroup"` chats.
    pub fn group_chat() -> FilterBox {
        chat_types(["group", "supergroup"])
    }
}
