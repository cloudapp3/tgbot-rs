//! Handler execution context, update classification, and command extraction.

use std::sync::Arc;

use tgbot_rs::Bot;
use tgbot_rs::types::{Chat, MaybeInaccessibleMessage, Message, Update, User};

/// Controls whether an [`Update`] continues propagating to subsequent handlers
/// and lower-priority groups after a handler completes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Stop evaluating further handlers or groups for this update.
    Stop,
    /// Continue evaluating subsequent matching handlers and groups.
    Continue,
}

/// Discriminant of the payload carried by a Telegram [`Update`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UpdateKind {
    Message,
    EditedMessage,
    ChannelPost,
    EditedChannelPost,
    BusinessConnection,
    BusinessMessage,
    EditedBusinessMessage,
    DeletedBusinessMessages,
    GuestMessage,
    MessageReaction,
    MessageReactionCount,
    InlineQuery,
    ChosenInlineResult,
    CallbackQuery,
    ShippingQuery,
    PreCheckoutQuery,
    PurchasedPaidMedia,
    Poll,
    PollAnswer,
    MyChatMember,
    ChatMember,
    ChatJoinRequest,
    ChatBoost,
    RemovedChatBoost,
    ManagedBot,
    Subscription,
    StoppedMessageGeneration,
    Unknown,
}

impl UpdateKind {
    /// Detect which payload field is populated on `update`.
    pub fn from_update(update: &Update) -> Self {
        if update.message.is_some() {
            Self::Message
        } else if update.edited_message.is_some() {
            Self::EditedMessage
        } else if update.channel_post.is_some() {
            Self::ChannelPost
        } else if update.edited_channel_post.is_some() {
            Self::EditedChannelPost
        } else if update.business_connection.is_some() {
            Self::BusinessConnection
        } else if update.business_message.is_some() {
            Self::BusinessMessage
        } else if update.edited_business_message.is_some() {
            Self::EditedBusinessMessage
        } else if update.deleted_business_messages.is_some() {
            Self::DeletedBusinessMessages
        } else if update.guest_message.is_some() {
            Self::GuestMessage
        } else if update.message_reaction.is_some() {
            Self::MessageReaction
        } else if update.message_reaction_count.is_some() {
            Self::MessageReactionCount
        } else if update.inline_query.is_some() {
            Self::InlineQuery
        } else if update.chosen_inline_result.is_some() {
            Self::ChosenInlineResult
        } else if update.callback_query.is_some() {
            Self::CallbackQuery
        } else if update.shipping_query.is_some() {
            Self::ShippingQuery
        } else if update.pre_checkout_query.is_some() {
            Self::PreCheckoutQuery
        } else if update.purchased_paid_media.is_some() {
            Self::PurchasedPaidMedia
        } else if update.poll.is_some() {
            Self::Poll
        } else if update.poll_answer.is_some() {
            Self::PollAnswer
        } else if update.my_chat_member.is_some() {
            Self::MyChatMember
        } else if update.chat_member.is_some() {
            Self::ChatMember
        } else if update.chat_join_request.is_some() {
            Self::ChatJoinRequest
        } else if update.chat_boost.is_some() {
            Self::ChatBoost
        } else if update.removed_chat_boost.is_some() {
            Self::RemovedChatBoost
        } else if update.managed_bot.is_some() {
            Self::ManagedBot
        } else if update.subscription.is_some() {
            Self::Subscription
        } else if update.stopped_message_generation.is_some() {
            Self::StoppedMessageGeneration
        } else {
            Self::Unknown
        }
    }

    /// Canonical wire name used in Telegram `allowed_updates` lists.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Message => "message",
            Self::EditedMessage => "edited_message",
            Self::ChannelPost => "channel_post",
            Self::EditedChannelPost => "edited_channel_post",
            Self::BusinessConnection => "business_connection",
            Self::BusinessMessage => "business_message",
            Self::EditedBusinessMessage => "edited_business_message",
            Self::DeletedBusinessMessages => "deleted_business_messages",
            Self::GuestMessage => "guest_message",
            Self::MessageReaction => "message_reaction",
            Self::MessageReactionCount => "message_reaction_count",
            Self::InlineQuery => "inline_query",
            Self::ChosenInlineResult => "chosen_inline_result",
            Self::CallbackQuery => "callback_query",
            Self::ShippingQuery => "shipping_query",
            Self::PreCheckoutQuery => "pre_checkout_query",
            Self::PurchasedPaidMedia => "purchased_paid_media",
            Self::Poll => "poll",
            Self::PollAnswer => "poll_answer",
            Self::MyChatMember => "my_chat_member",
            Self::ChatMember => "chat_member",
            Self::ChatJoinRequest => "chat_join_request",
            Self::ChatBoost => "chat_boost",
            Self::RemovedChatBoost => "removed_chat_boost",
            Self::ManagedBot => "managed_bot",
            Self::Subscription => "subscription",
            Self::StoppedMessageGeneration => "stopped_message_generation",
            Self::Unknown => "unknown",
        }
    }
}

/// A parsed slash command from the start of a message (`/cmd` or `/cmd@bot args`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParsedCommand<'a> {
    /// Command name without leading `/` or `@bot` suffix (original casing).
    pub name: &'a str,
    /// Optional target bot username without `@` when invoked as `/cmd@bot_name`.
    pub bot_username: Option<&'a str>,
    /// Trimmed argument remainder following the command token.
    pub args: &'a str,
}

/// Shared per-update context passed to filters, middleware, and handlers.
#[derive(Clone)]
pub struct Context {
    bot: Bot,
    update: Arc<Update>,
    kind: UpdateKind,
}

impl Context {
    /// Construct a context for an incoming [`Update`].
    pub fn new(bot: Bot, update: impl Into<Arc<Update>>) -> Self {
        let update = update.into();
        let kind = UpdateKind::from_update(&update);
        Self { bot, update, kind }
    }

    pub fn bot(&self) -> &Bot {
        &self.bot
    }

    pub fn update(&self) -> &Update {
        &self.update
    }

    pub fn update_arc(&self) -> &Arc<Update> {
        &self.update
    }

    pub fn update_id(&self) -> i64 {
        self.update.update_id
    }

    pub fn kind(&self) -> UpdateKind {
        self.kind
    }

    /// Return the primary [`Message`] associated with this update, including
    /// edited messages, channel posts, business messages, or accessible
    /// callback-query origin messages.
    pub fn effective_message(&self) -> Option<&Message> {
        let u = &*self.update;
        if let Some(msg) = u
            .message
            .as_ref()
            .or(u.edited_message.as_ref())
            .or(u.channel_post.as_ref())
            .or(u.edited_channel_post.as_ref())
            .or(u.business_message.as_ref())
            .or(u.edited_business_message.as_ref())
            .or(u.guest_message.as_ref())
        {
            return Some(msg);
        }
        if let Some(cb) = u.callback_query.as_ref()
            && let Some(MaybeInaccessibleMessage::Message(msg)) = cb.message.as_ref()
        {
            return Some(msg);
        }
        None
    }

    /// Return the primary [`Chat`] associated with this update.
    pub fn effective_chat(&self) -> Option<&Chat> {
        if let Some(msg) = self.effective_message() {
            return Some(&msg.chat);
        }
        let u = &*self.update;
        if let Some(cb) = u.callback_query.as_ref()
            && let Some(MaybeInaccessibleMessage::InaccessibleMessage(im)) = cb.message.as_ref()
        {
            return Some(&im.chat);
        }
        if let Some(m) = u.my_chat_member.as_ref().or(u.chat_member.as_ref()) {
            return Some(&m.chat);
        }
        if let Some(req) = u.chat_join_request.as_ref() {
            return Some(&req.chat);
        }
        if let Some(react) = u.message_reaction.as_ref() {
            return Some(&react.chat);
        }
        if let Some(rc) = u.message_reaction_count.as_ref() {
            return Some(&rc.chat);
        }
        if let Some(boost) = u.chat_boost.as_ref() {
            return Some(&boost.chat);
        }
        if let Some(rem) = u.removed_chat_boost.as_ref() {
            return Some(&rem.chat);
        }
        None
    }

    /// Return the acting [`User`] associated with this update, if any.
    pub fn effective_user(&self) -> Option<&User> {
        let u = &*self.update;
        if let Some(cb) = u.callback_query.as_ref() {
            return Some(&cb.from);
        }
        if let Some(msg) = self.effective_message()
            && let Some(from) = msg.from.as_ref()
        {
            return Some(from);
        }
        if let Some(m) = u.my_chat_member.as_ref().or(u.chat_member.as_ref()) {
            return Some(&m.from);
        }
        if let Some(req) = u.chat_join_request.as_ref() {
            return Some(&req.from);
        }
        if let Some(iq) = u.inline_query.as_ref() {
            return Some(&iq.from);
        }
        if let Some(cir) = u.chosen_inline_result.as_ref() {
            return Some(&cir.from);
        }
        if let Some(sq) = u.shipping_query.as_ref() {
            return Some(&sq.from);
        }
        if let Some(pq) = u.pre_checkout_query.as_ref() {
            return Some(&pq.from);
        }
        if let Some(pa) = u.poll_answer.as_ref() {
            return pa.user.as_ref();
        }
        if let Some(react) = u.message_reaction.as_ref() {
            return react.user.as_ref();
        }
        None
    }

    /// Return callback query data payload when this update is a `callback_query`.
    pub fn callback_data(&self) -> Option<&str> {
        self.update
            .callback_query
            .as_ref()
            .and_then(|cb| cb.data.as_deref())
    }

    /// Parse a leading `/command` or `/command@bot args` from text or caption
    /// on regular/edited message updates (not callback button clicks).
    pub fn command(&self) -> Option<ParsedCommand<'_>> {
        if self.update.callback_query.is_some() {
            return None;
        }
        let msg = self.effective_message()?;
        let raw = msg.text.as_deref().or(msg.caption.as_deref())?.trim_start();
        parse_command_str(raw)
    }

    /// Parse a leading slash command and reject commands explicitly addressed
    /// to a different `@bot_username`.
    pub fn command_for_bot(
        &self,
        expected_bot_username: Option<&str>,
    ) -> Option<ParsedCommand<'_>> {
        let parsed = self.command()?;
        if let (Some(target), Some(expected)) = (parsed.bot_username, expected_bot_username) {
            let clean_expected = expected.trim_start_matches('@');
            if !clean_expected.is_empty() && !target.eq_ignore_ascii_case(clean_expected) {
                return None;
            }
        }
        Some(parsed)
    }
}

/// Parse `/command` or `/command@bot arg1 arg2` from trimmed text.
pub fn parse_command_str(text: &str) -> Option<ParsedCommand<'_>> {
    let rest = text.strip_prefix('/')?;
    let token_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let token = &rest[..token_end];
    if token.is_empty() {
        return None;
    }
    let (name, bot_username) = match token.split_once('@') {
        Some((cmd, bot)) => {
            if cmd.is_empty() || bot.is_empty() {
                return None;
            }
            (cmd, Some(bot))
        }
        None => (token, None),
    };
    if !name
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
    {
        return None;
    }
    let args = rest[token_end..].trim();
    Some(ParsedCommand {
        name,
        bot_username,
        args,
    })
}
