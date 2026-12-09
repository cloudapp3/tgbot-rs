// GENERATED FILE — do not edit by hand.
// Source: apigen IR v1 · Bot API 10.3 (August 24, 2026)
// Regenerate: cargo run -p codegen -- tools/codegen/testdata/<ir.json> crates/core/src

use serde::Serialize;

use crate::Bot;
use crate::types::*;

/// Parameters for Telegram [`addStickerToSet`](https://core.telegram.org/bots/api#addstickertoset).
///
/// Use this method to add a new sticker to a set created by the bot. Emoji sticker sets can have up
/// to 200 stickers. Other sticker sets can have up to 120 stickers. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct AddStickerToSetParams {
    /// User identifier of sticker set owner
    pub user_id: i64,
    /// Sticker set name
    pub name: String,
    /// A JSON-serialized object with information about the added sticker. If exactly the same sticker had
    /// already been added to the set, then the set isn't changed.
    pub sticker: InputSticker,
}

impl AddStickerToSetParams {
    /// Construct with the required parameters: `user_id`, `name`, `sticker`.
    #[must_use]
    pub fn new(user_id: impl Into<i64>, name: impl Into<String>, sticker: InputSticker) -> Self {
        Self {
            user_id: user_id.into(),
            name: name.into(),
            sticker,
        }
    }
}

/// Parameters for Telegram [`answerCallbackQuery`](https://core.telegram.org/bots/api#answercallbackquery).
///
/// Use this method to send answers to callback queries sent from inline keyboards . The answer will
/// be displayed to the user as a notification at the top of the chat screen or as an alert. On
/// success, True is returned.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct AnswerCallbackQueryParams {
    /// Unique identifier for the query to be answered
    pub callback_query_id: String,
    /// Text of the notification. If not specified, nothing will be shown to the user, 0-200 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// If True , an alert will be shown by the client instead of a notification at the top of the chat
    /// screen. Defaults to False .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_alert: Option<bool>,
    /// URL that will be opened by the user's client. If you have created a Game and accepted the
    /// conditions via @BotFather , specify the URL that opens your game - note that this will only work
    /// if the query comes from a callback_game button. Otherwise, you may use links like
    /// t.me/your_bot?start=XXXX that open your bot with a parameter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The maximum amount of time in seconds that the result of the callback query may be cached
    /// client-side. Defaults to 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_time: Option<i64>,
}

impl AnswerCallbackQueryParams {
    /// Construct with the required parameters: `callback_query_id`.
    #[must_use]
    pub fn new(callback_query_id: impl Into<String>) -> Self {
        Self {
            callback_query_id: callback_query_id.into(),
            text: None,
            show_alert: None,
            url: None,
            cache_time: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn show_alert(mut self, value: bool) -> Self {
        self.show_alert = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn cache_time(mut self, value: impl Into<i64>) -> Self {
        self.cache_time = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`answerChatJoinRequestQuery`](https://core.telegram.org/bots/api#answerchatjoinrequestquery).
///
/// Use this method to process a received chat join request query. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct AnswerChatJoinRequestQueryParams {
    /// Unique identifier of the join request query
    pub chat_join_request_query_id: String,
    /// Result of the query. Must be either “approve” to allow the user to join the chat, “decline” to
    /// disallow the user to join the chat, or “queue” to leave the decision to other administrators.
    pub result: String,
}

impl AnswerChatJoinRequestQueryParams {
    /// Construct with the required parameters: `chat_join_request_query_id`, `result`.
    #[must_use]
    pub fn new(chat_join_request_query_id: impl Into<String>, result: impl Into<String>) -> Self {
        Self {
            chat_join_request_query_id: chat_join_request_query_id.into(),
            result: result.into(),
        }
    }
}

/// Parameters for Telegram [`answerGuestQuery`](https://core.telegram.org/bots/api#answerguestquery).
///
/// Use this method to reply to a received guest message. On success, a SentGuestMessage object is
/// returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AnswerGuestQueryParams {
    /// Unique identifier for the query to be answered
    pub guest_query_id: String,
    /// A JSON-serialized object describing the message to be sent
    pub result: InlineQueryResult,
}

impl AnswerGuestQueryParams {
    /// Construct with the required parameters: `guest_query_id`, `result`.
    #[must_use]
    pub fn new(guest_query_id: impl Into<String>, result: InlineQueryResult) -> Self {
        Self {
            guest_query_id: guest_query_id.into(),
            result,
        }
    }
}

/// Parameters for Telegram [`answerInlineQuery`](https://core.telegram.org/bots/api#answerinlinequery).
///
/// Use this method to send answers to an inline query. On success, True is returned. No more than 50
/// results per query are allowed.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct AnswerInlineQueryParams {
    /// Unique identifier for the answered query
    pub inline_query_id: String,
    /// A JSON-serialized Array of results for the inline query
    pub results: Vec<InlineQueryResult>,
    /// The maximum amount of time in seconds that the result of the inline query may be cached on the
    /// server. Defaults to 300.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_time: Option<i64>,
    /// Pass True if results may be cached on the server side only for the user that sent the query. By
    /// default, results may be returned to any user who sends the same query.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_personal: Option<bool>,
    /// Pass the offset that a client should send in the next query with the same text to receive more
    /// results. Pass an empty string if there are no more results or if you don't support pagination.
    /// Offset length can't exceed 64 bytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_offset: Option<String>,
    /// A JSON-serialized object describing a button to be shown above inline query results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub button: Option<InlineQueryResultsButton>,
}

impl AnswerInlineQueryParams {
    /// Construct with the required parameters: `inline_query_id`, `results`.
    #[must_use]
    pub fn new(inline_query_id: impl Into<String>, results: Vec<InlineQueryResult>) -> Self {
        Self {
            inline_query_id: inline_query_id.into(),
            results,
            cache_time: None,
            is_personal: None,
            next_offset: None,
            button: None,
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn cache_time(mut self, value: impl Into<i64>) -> Self {
        self.cache_time = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn is_personal(mut self, value: bool) -> Self {
        self.is_personal = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn next_offset(mut self, value: impl Into<String>) -> Self {
        self.next_offset = Some(value.into());
        self
    }

    /// Sets `InlineQueryResultsButton`.
    #[must_use]
    pub fn button(mut self, value: InlineQueryResultsButton) -> Self {
        self.button = Some(value);
        self
    }
}

/// Parameters for Telegram [`answerPreCheckoutQuery`](https://core.telegram.org/bots/api#answerprecheckoutquery).
///
/// Once the user has confirmed their payment and shipping details, the Bot API sends the final
/// confirmation in the form of an Update with the field pre_checkout_query . Use this method to
/// respond to such pre-checkout queries. On success, True is returned. Note: The Bot API must receive
/// an answer within 10 seconds after the pre-checkout query was sent.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct AnswerPreCheckoutQueryParams {
    /// Unique identifier for the query to be answered
    pub pre_checkout_query_id: String,
    /// Specify True if everything is alright (goods are available, etc.) and the bot is ready to proceed
    /// with the order. Use False if there are any problems.
    pub ok: bool,
    /// Required if ok is False . Error message in human readable form that explains the reason for
    /// failure to proceed with the checkout (e.g. "Sorry, somebody just bought the last of our amazing
    /// black T-shirts while you were busy filling out your payment details. Please choose a different
    /// color or garment!"). Telegram will display this message to the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
}

impl AnswerPreCheckoutQueryParams {
    /// Construct with the required parameters: `pre_checkout_query_id`, `ok`.
    #[must_use]
    pub fn new(pre_checkout_query_id: impl Into<String>, ok: bool) -> Self {
        Self {
            pre_checkout_query_id: pre_checkout_query_id.into(),
            ok,
            error_message: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn error_message(mut self, value: impl Into<String>) -> Self {
        self.error_message = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`answerShippingQuery`](https://core.telegram.org/bots/api#answershippingquery).
///
/// If you sent an invoice requesting a shipping address and the parameter is_flexible was specified,
/// the Bot API will send an Update with a shipping_query field to the bot. Use this method to reply
/// to shipping queries. On success, True is returned.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct AnswerShippingQueryParams {
    /// Unique identifier for the query to be answered
    pub shipping_query_id: String,
    /// Pass True if delivery to the specified address is possible and False if there are any problems
    /// (for example, if delivery to the specified address is not possible)
    pub ok: bool,
    /// Required if ok is True . A JSON-serialized Array of available shipping options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_options: Option<Vec<ShippingOption>>,
    /// Required if ok is False . Error message in human readable form that explains why it is impossible
    /// to complete the order (e.g. “Sorry, delivery to your desired address is unavailable”). Telegram
    /// will display this message to the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
}

impl AnswerShippingQueryParams {
    /// Construct with the required parameters: `shipping_query_id`, `ok`.
    #[must_use]
    pub fn new(shipping_query_id: impl Into<String>, ok: bool) -> Self {
        Self {
            shipping_query_id: shipping_query_id.into(),
            ok,
            shipping_options: None,
            error_message: None,
        }
    }

    /// Sets `Array of ShippingOption`.
    #[must_use]
    pub fn shipping_options(mut self, value: Vec<ShippingOption>) -> Self {
        self.shipping_options = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn error_message(mut self, value: impl Into<String>) -> Self {
        self.error_message = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`answerWebAppQuery`](https://core.telegram.org/bots/api#answerwebappquery).
///
/// Use this method to set the result of an interaction with a Web App and send a corresponding
/// message on behalf of the user to the chat from which the query originated. On success, a
/// SentWebAppMessage object is returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AnswerWebAppQueryParams {
    /// Unique identifier for the query to be answered
    pub web_app_query_id: String,
    /// A JSON-serialized object describing the message to be sent
    pub result: InlineQueryResult,
}

impl AnswerWebAppQueryParams {
    /// Construct with the required parameters: `web_app_query_id`, `result`.
    #[must_use]
    pub fn new(web_app_query_id: impl Into<String>, result: InlineQueryResult) -> Self {
        Self {
            web_app_query_id: web_app_query_id.into(),
            result,
        }
    }
}

/// Parameters for Telegram [`approveChatJoinRequest`](https://core.telegram.org/bots/api#approvechatjoinrequest).
///
/// Use this method to approve a chat join request. The bot must be an administrator in the chat for
/// this to work and must have the can_invite_users administrator right. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ApproveChatJoinRequestParams {
    /// Unique identifier for the target chat or username of the target channel in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier of the target user
    pub user_id: i64,
}

impl ApproveChatJoinRequestParams {
    /// Construct with the required parameters: `chat_id`, `user_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, user_id: impl Into<i64>) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id: user_id.into(),
        }
    }
}

/// Parameters for Telegram [`approveSuggestedPost`](https://core.telegram.org/bots/api#approvesuggestedpost).
///
/// Use this method to approve a suggested post in a direct messages chat. The bot must have the
/// 'can_post_messages' administrator right in the corresponding channel chat. Returns True on
/// success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct ApproveSuggestedPostParams {
    /// Unique identifier for the target direct messages chat
    pub chat_id: i64,
    /// Identifier of a suggested post message to approve
    pub message_id: i64,
    /// Point in time (Unix timestamp) when the post is expected to be published; omit if the date has
    /// already been specified when the suggested post was created. If specified, then the date must be
    /// not more than 2678400 seconds (30 days) in the future.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_date: Option<i64>,
}

impl ApproveSuggestedPostParams {
    /// Construct with the required parameters: `chat_id`, `message_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<i64>, message_id: impl Into<i64>) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_id: message_id.into(),
            send_date: None,
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn send_date(mut self, value: impl Into<i64>) -> Self {
        self.send_date = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`banChatMember`](https://core.telegram.org/bots/api#banchatmember).
///
/// Use this method to ban a user in a group, a supergroup or a channel. In the case of supergroups
/// and channels, the user will not be able to return to the chat on their own using invite links,
/// etc., unless unbanned first. The bot must be an administrator in the chat for this to work and
/// must have the appropriate administrator rights. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BanChatMemberParams {
    /// Unique identifier for the target group or username of the target supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier of the target user
    pub user_id: i64,
    /// Date when the user will be unbanned; Unix time. If user is banned for more than 366 days or less
    /// than 30 seconds from the current time they are considered to be banned forever. Applied for
    /// supergroups and channels only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until_date: Option<i64>,
    /// Pass True to delete all messages from the chat for the user that is being removed. If False , the
    /// user will be able to see messages in the group that were sent before the user was removed. Always
    /// True for supergroups and channels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revoke_messages: Option<bool>,
}

impl BanChatMemberParams {
    /// Construct with the required parameters: `chat_id`, `user_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, user_id: impl Into<i64>) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id: user_id.into(),
            until_date: None,
            revoke_messages: None,
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn until_date(mut self, value: impl Into<i64>) -> Self {
        self.until_date = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn revoke_messages(mut self, value: bool) -> Self {
        self.revoke_messages = Some(value);
        self
    }
}

/// Parameters for Telegram [`banChatSenderChat`](https://core.telegram.org/bots/api#banchatsenderchat).
///
/// Use this method to ban a channel chat in a supergroup or a channel. Until the chat is unbanned ,
/// the owner of the banned chat won't be able to send messages on behalf of any of their channels .
/// The bot must be an administrator in the supergroup or channel for this to work and must have the
/// appropriate administrator rights. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BanChatSenderChatParams {
    /// Unique identifier for the target chat or username of the target channel in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier of the target sender chat
    pub sender_chat_id: i64,
}

impl BanChatSenderChatParams {
    /// Construct with the required parameters: `chat_id`, `sender_chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, sender_chat_id: impl Into<i64>) -> Self {
        Self {
            chat_id: chat_id.into(),
            sender_chat_id: sender_chat_id.into(),
        }
    }
}

/// Parameters for Telegram [`close`](https://core.telegram.org/bots/api#close).
///
/// Use this method to close the bot instance before moving it from one local server to another. You
/// need to delete the webhook before calling this method to ensure that the bot isn't launched again
/// after server restart. The method will return error 429 in the first 10 minutes after the bot is
/// launched. Returns True on success. Requires no parameters.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct CloseParams {}

impl CloseParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {}
    }
}

/// Parameters for Telegram [`closeForumTopic`](https://core.telegram.org/bots/api#closeforumtopic).
///
/// Use this method to close an open topic in a forum supergroup chat. The bot must be an
/// administrator in the chat for this to work and must have the can_manage_topics administrator
/// rights, unless it is the creator of the topic. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CloseForumTopicParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread of the forum topic
    pub message_thread_id: i64,
}

impl CloseForumTopicParams {
    /// Construct with the required parameters: `chat_id`, `message_thread_id`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        message_thread_id: impl Into<i64>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id: message_thread_id.into(),
        }
    }
}

/// Parameters for Telegram [`closeGeneralForumTopic`](https://core.telegram.org/bots/api#closegeneralforumtopic).
///
/// Use this method to close an open 'General' topic in a forum supergroup chat. The bot must be an
/// administrator in the chat for this to work and must have the can_manage_topics administrator
/// rights. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CloseGeneralForumTopicParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
}

impl CloseGeneralForumTopicParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

/// Parameters for Telegram [`convertGiftToStars`](https://core.telegram.org/bots/api#convertgifttostars).
///
/// Converts a given regular gift to Telegram Stars. Requires the can_convert_gifts_to_stars business
/// bot right. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct ConvertGiftToStarsParams {
    /// Unique identifier of the business connection
    pub business_connection_id: String,
    /// Unique identifier of the regular gift that should be converted to Telegram Stars
    pub owned_gift_id: String,
}

impl ConvertGiftToStarsParams {
    /// Construct with the required parameters: `business_connection_id`, `owned_gift_id`.
    #[must_use]
    pub fn new(
        business_connection_id: impl Into<String>,
        owned_gift_id: impl Into<String>,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            owned_gift_id: owned_gift_id.into(),
        }
    }
}

/// Parameters for Telegram [`copyMessage`](https://core.telegram.org/bots/api#copymessage).
///
/// Use this method to copy messages of any kind. Service messages, paid media messages, giveaway
/// messages, giveaway winners messages, and invoice messages can't be copied. A quiz poll can be
/// copied only if the value of the field correct_option_ids is known to the bot. The method is
/// analogous to the method forwardMessage , but the copied message doesn't have a link to the
/// original message. Returns the MessageId of the sent message on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CopyMessageParams {
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// Unique identifier for the chat where the original message was sent (or username of the target bot,
    /// supergroup or channel in the format @username )
    pub from_chat_id: crate::chat_id::ChatId,
    /// Message identifier in the chat specified in from_chat_id
    pub message_id: i64,
    /// New start timestamp for the copied video in the message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_start_timestamp: Option<i64>,
    /// New caption for media, 0-1024 characters after entities parsing. If not specified, the original
    /// caption is kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Mode for parsing entities in the new caption. See formatting options for more details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in the new caption, which can be specified
    /// instead of parse_mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Pass True if the caption must be shown above the message media. Ignored if a new caption isn't
    /// specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; only available when copying to
    /// private chats
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_post_parameters: Option<SuggestedPostParameters>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// Additional interface options. A JSON-serialized object for an inline keyboard , custom reply
    /// keyboard , instructions to remove a reply keyboard or to force a reply from the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<ReplyMarkup>,
}

impl CopyMessageParams {
    /// Construct with the required parameters: `chat_id`, `from_chat_id`, `message_id`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        from_chat_id: impl Into<crate::chat_id::ChatId>,
        message_id: impl Into<i64>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            from_chat_id: from_chat_id.into(),
            message_id: message_id.into(),
            video_start_timestamp: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn video_start_timestamp(mut self, value: impl Into<i64>) -> Self {
        self.video_start_timestamp = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<String>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn caption_entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.caption_entities = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `SuggestedPostParameters`.
    #[must_use]
    pub fn suggested_post_parameters(mut self, value: SuggestedPostParameters) -> Self {
        self.suggested_post_parameters = Some(value);
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup or ReplyKeyboardMarkup or ReplyKeyboardRemove or ForceReply`.
    #[must_use]
    pub fn reply_markup(mut self, value: ReplyMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`copyMessages`](https://core.telegram.org/bots/api#copymessages).
///
/// Use this method to copy messages of any kind. If some of the specified messages can't be found or
/// copied, they are skipped. Service messages, paid media messages, giveaway messages, giveaway
/// winners messages, and invoice messages can't be copied. A quiz poll can be copied only if the
/// value of the field correct_option_ids is known to the bot. The method is analogous to the method
/// forwardMessages , but the copied messages don't have a link to the original message. Album
/// grouping is kept for copied messages. On success, an Array of MessageId of the sent messages is
/// returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CopyMessagesParams {
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the messages will be sent; required if the
    /// messages are sent to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// Unique identifier for the chat where the original messages were sent (or username of the target
    /// bot, supergroup or channel in the format @username )
    pub from_chat_id: crate::chat_id::ChatId,
    /// A JSON-serialized list of 1-100 identifiers of messages in the chat from_chat_id to copy. The
    /// identifiers must be specified in a strictly increasing order.
    pub message_ids: Vec<i64>,
    /// Sends the messages silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent messages from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to copy the messages without their captions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remove_caption: Option<bool>,
}

impl CopyMessagesParams {
    /// Construct with the required parameters: `chat_id`, `from_chat_id`, `message_ids`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        from_chat_id: impl Into<crate::chat_id::ChatId>,
        message_ids: Vec<i64>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            from_chat_id: from_chat_id.into(),
            message_ids,
            disable_notification: None,
            protect_content: None,
            remove_caption: None,
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn remove_caption(mut self, value: bool) -> Self {
        self.remove_caption = Some(value);
        self
    }
}

/// Parameters for Telegram [`createChatInviteLink`](https://core.telegram.org/bots/api#createchatinvitelink).
///
/// Use this method to create an additional invite link for a chat. The bot must be an administrator
/// in the chat for this to work and must have the appropriate administrator rights. The link can be
/// revoked using the method revokeChatInviteLink . Returns the new invite link as ChatInviteLink
/// object.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CreateChatInviteLinkParams {
    /// Unique identifier for the target chat or username of the target channel in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Invite link name; 0-32 characters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Point in time (Unix timestamp) when the link will expire
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_date: Option<i64>,
    /// The maximum number of users that can be members of the chat simultaneously after joining the chat
    /// via this invite link; 1-99999
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_limit: Option<i64>,
    /// True , if users joining the chat via the link need to be approved by chat administrators. If True
    /// , member_limit can't be specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creates_join_request: Option<bool>,
}

impl CreateChatInviteLinkParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
            name: None,
            expire_date: None,
            member_limit: None,
            creates_join_request: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn expire_date(mut self, value: impl Into<i64>) -> Self {
        self.expire_date = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn member_limit(mut self, value: impl Into<i64>) -> Self {
        self.member_limit = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn creates_join_request(mut self, value: bool) -> Self {
        self.creates_join_request = Some(value);
        self
    }
}

/// Parameters for Telegram [`createChatSubscriptionInviteLink`](https://core.telegram.org/bots/api#createchatsubscriptioninvitelink).
///
/// Use this method to create a subscription invite link for a channel chat. The bot must have the
/// can_invite_users administrator rights. The link can be edited using the method
/// editChatSubscriptionInviteLink or revoked using the method revokeChatInviteLink . Returns the new
/// invite link as a ChatInviteLink object.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CreateChatSubscriptionInviteLinkParams {
    /// Unique identifier for the target channel chat or username of the target channel in the format
    /// @username
    pub chat_id: crate::chat_id::ChatId,
    /// Invite link name; 0-32 characters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The number of seconds the subscription will be active for before the next payment. Currently, it
    /// must always be 2592000 (30 days).
    pub subscription_period: i64,
    /// The amount of Telegram Stars a user must pay initially and after each subsequent subscription
    /// period to be a member of the chat; 1-10000
    pub subscription_price: i64,
}

impl CreateChatSubscriptionInviteLinkParams {
    /// Construct with the required parameters: `chat_id`, `subscription_period`, `subscription_price`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        subscription_period: impl Into<i64>,
        subscription_price: impl Into<i64>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            name: None,
            subscription_period: subscription_period.into(),
            subscription_price: subscription_price.into(),
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`createForumTopic`](https://core.telegram.org/bots/api#createforumtopic).
///
/// Use this method to create a topic in a forum supergroup chat or a private chat with a user. In the
/// case of a supergroup chat the bot must be an administrator in the chat for this to work and must
/// have the can_manage_topics administrator right. Returns information about the created topic as a
/// ForumTopic object.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CreateForumTopicParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Topic name, 1-128 characters
    pub name: String,
    /// Color of the topic icon in RGB format. Currently, must be one of 7322096 (0x6FB9F0), 16766590
    /// (0xFFD67E), 13338331 (0xCB86DB), 9367192 (0x8EEE98), 16749490 (0xFF93B2), or 16478047 (0xFB6F5F).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_color: Option<i64>,
    /// Unique identifier of the custom emoji shown as the topic icon. Use getForumTopicIconStickers to
    /// get all allowed custom emoji identifiers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_custom_emoji_id: Option<String>,
}

impl CreateForumTopicParams {
    /// Construct with the required parameters: `chat_id`, `name`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, name: impl Into<String>) -> Self {
        Self {
            chat_id: chat_id.into(),
            name: name.into(),
            icon_color: None,
            icon_custom_emoji_id: None,
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn icon_color(mut self, value: impl Into<i64>) -> Self {
        self.icon_color = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn icon_custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.icon_custom_emoji_id = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`createInvoiceLink`](https://core.telegram.org/bots/api#createinvoicelink).
///
/// Use this method to create a link for an invoice. Returns the created invoice link as String on
/// success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct CreateInvoiceLinkParams {
    /// Unique identifier of the business connection on behalf of which the link will be created. For
    /// payments in Telegram Stars only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Product name, 1-32 characters
    pub title: String,
    /// Product description, 1-255 characters
    pub description: String,
    /// Bot-defined invoice payload, 1-128 bytes. This will not be displayed to the user, use it for your
    /// internal processes.
    pub payload: String,
    /// Payment provider token, obtained via @BotFather . Pass an empty string for payments in Telegram
    /// Stars .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_token: Option<String>,
    /// Three-letter ISO 4217 currency code, see more on currencies . Pass “XTR” for payments in Telegram
    /// Stars .
    pub currency: String,
    /// Price breakdown, a JSON-serialized list of components (e.g. product price, tax, discount, delivery
    /// cost, delivery tax, bonus, etc.). Must contain exactly one item for payments in Telegram Stars .
    pub prices: Vec<LabeledPrice>,
    /// The number of seconds the subscription will be active for before the next payment. The currency
    /// must be set to “XTR” (Telegram Stars) if the parameter is used. Currently, it must always be
    /// 2592000 (30 days) if specified. Any number of subscriptions can be active for a given bot at the
    /// same time, including multiple concurrent subscriptions from the same user. Subscription price must
    /// no exceed 10000 Telegram Stars.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_period: Option<i64>,
    /// The maximum accepted amount for tips in the smallest units of the currency (integer, not
    /// float/double). For example, for a maximum tip of US$ 1.45 pass max_tip_amount = 145 . See the exp
    /// parameter in currencies.json , it shows the number of digits past the decimal point for each
    /// currency (2 for the majority of currencies). Defaults to 0. Not supported for payments in Telegram
    /// Stars .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tip_amount: Option<i64>,
    /// A JSON-serialized Array of suggested amounts of tips in the smallest units of the currency
    /// (integer, not float/double). At most 4 suggested tip amounts can be specified. The suggested tip
    /// amounts must be positive, passed in a strictly increased order and must not exceed max_tip_amount
    /// .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_tip_amounts: Option<Vec<i64>>,
    /// JSON-serialized data about the invoice, which will be shared with the payment provider. A detailed
    /// description of required fields should be provided by the payment provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_data: Option<String>,
    /// URL of the product photo for the invoice. Can be a photo of the goods or a marketing image for a
    /// service.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_url: Option<String>,
    /// Photo size in bytes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_size: Option<i64>,
    /// Photo width
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_width: Option<i64>,
    /// Photo height
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_height: Option<i64>,
    /// Pass True if you require the user's full name to complete the order. Ignored for payments in
    /// Telegram Stars .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub need_name: Option<bool>,
    /// Pass True if you require the user's phone number to complete the order. Ignored for payments in
    /// Telegram Stars .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub need_phone_number: Option<bool>,
    /// Pass True if you require the user's email address to complete the order. Ignored for payments in
    /// Telegram Stars .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub need_email: Option<bool>,
    /// Pass True if you require the user's shipping address to complete the order. Ignored for payments
    /// in Telegram Stars .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub need_shipping_address: Option<bool>,
    /// Pass True if the user's phone number should be sent to the provider. Ignored for payments in
    /// Telegram Stars .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_phone_number_to_provider: Option<bool>,
    /// Pass True if the user's email address should be sent to the provider. Ignored for payments in
    /// Telegram Stars .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_email_to_provider: Option<bool>,
    /// Pass True if the final price depends on the shipping method. Ignored for payments in Telegram
    /// Stars .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_flexible: Option<bool>,
}

impl CreateInvoiceLinkParams {
    /// Construct with the required parameters: `title`, `description`, `payload`, `currency`, `prices`.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        description: impl Into<String>,
        payload: impl Into<String>,
        currency: impl Into<String>,
        prices: Vec<LabeledPrice>,
    ) -> Self {
        Self {
            business_connection_id: None,
            title: title.into(),
            description: description.into(),
            payload: payload.into(),
            provider_token: None,
            currency: currency.into(),
            prices,
            subscription_period: None,
            max_tip_amount: None,
            suggested_tip_amounts: None,
            provider_data: None,
            photo_url: None,
            photo_size: None,
            photo_width: None,
            photo_height: None,
            need_name: None,
            need_phone_number: None,
            need_email: None,
            need_shipping_address: None,
            send_phone_number_to_provider: None,
            send_email_to_provider: None,
            is_flexible: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn provider_token(mut self, value: impl Into<String>) -> Self {
        self.provider_token = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn subscription_period(mut self, value: impl Into<i64>) -> Self {
        self.subscription_period = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn max_tip_amount(mut self, value: impl Into<i64>) -> Self {
        self.max_tip_amount = Some(value.into());
        self
    }

    /// Sets `Array of Integer`.
    #[must_use]
    pub fn suggested_tip_amounts(mut self, value: Vec<i64>) -> Self {
        self.suggested_tip_amounts = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn provider_data(mut self, value: impl Into<String>) -> Self {
        self.provider_data = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn photo_url(mut self, value: impl Into<String>) -> Self {
        self.photo_url = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn photo_size(mut self, value: impl Into<i64>) -> Self {
        self.photo_size = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn photo_width(mut self, value: impl Into<i64>) -> Self {
        self.photo_width = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn photo_height(mut self, value: impl Into<i64>) -> Self {
        self.photo_height = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn need_name(mut self, value: bool) -> Self {
        self.need_name = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn need_phone_number(mut self, value: bool) -> Self {
        self.need_phone_number = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn need_email(mut self, value: bool) -> Self {
        self.need_email = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn need_shipping_address(mut self, value: bool) -> Self {
        self.need_shipping_address = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn send_phone_number_to_provider(mut self, value: bool) -> Self {
        self.send_phone_number_to_provider = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn send_email_to_provider(mut self, value: bool) -> Self {
        self.send_email_to_provider = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn is_flexible(mut self, value: bool) -> Self {
        self.is_flexible = Some(value);
        self
    }
}

/// Parameters for Telegram [`createNewStickerSet`](https://core.telegram.org/bots/api#createnewstickerset).
///
/// Use this method to create a new sticker set owned by a user. The bot will be able to edit the
/// sticker set thus created. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct CreateNewStickerSetParams {
    /// User identifier of created sticker set owner
    pub user_id: i64,
    /// Short name of sticker set, to be used in t.me/addstickers/ URLs (e.g., animals ). Can contain only
    /// English letters, digits and underscores. Must begin with a letter, can't contain consecutive
    /// underscores and must end in "_by_<bot_username>" . <bot_username> is case insensitive. 1-64
    /// characters.
    pub name: String,
    /// Sticker set title, 1-64 characters
    pub title: String,
    /// A JSON-serialized list of 1-50 initial stickers to be added to the sticker set
    pub stickers: Vec<InputSticker>,
    /// Type of stickers in the set, pass “regular”, “mask”, or “custom_emoji”. By default, a regular
    /// sticker set is created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sticker_type: Option<String>,
    /// Pass True if stickers in the sticker set must be repainted to the color of text when used in
    /// messages, the accent color if used as emoji status, white on chat photos, or another appropriate
    /// color based on context; for custom emoji sticker sets only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub needs_repainting: Option<bool>,
}

impl CreateNewStickerSetParams {
    /// Construct with the required parameters: `user_id`, `name`, `title`, `stickers`.
    #[must_use]
    pub fn new(
        user_id: impl Into<i64>,
        name: impl Into<String>,
        title: impl Into<String>,
        stickers: Vec<InputSticker>,
    ) -> Self {
        Self {
            user_id: user_id.into(),
            name: name.into(),
            title: title.into(),
            stickers,
            sticker_type: None,
            needs_repainting: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn sticker_type(mut self, value: impl Into<String>) -> Self {
        self.sticker_type = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn needs_repainting(mut self, value: bool) -> Self {
        self.needs_repainting = Some(value);
        self
    }
}

/// Parameters for Telegram [`declineChatJoinRequest`](https://core.telegram.org/bots/api#declinechatjoinrequest).
///
/// Use this method to decline a chat join request. The bot must be an administrator in the chat for
/// this to work and must have the can_invite_users administrator right. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeclineChatJoinRequestParams {
    /// Unique identifier for the target chat or username of the target channel in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier of the target user
    pub user_id: i64,
}

impl DeclineChatJoinRequestParams {
    /// Construct with the required parameters: `chat_id`, `user_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, user_id: impl Into<i64>) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id: user_id.into(),
        }
    }
}

/// Parameters for Telegram [`declineSuggestedPost`](https://core.telegram.org/bots/api#declinesuggestedpost).
///
/// Use this method to decline a suggested post in a direct messages chat. The bot must have the
/// 'can_manage_direct_messages' administrator right in the corresponding channel chat. Returns True
/// on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct DeclineSuggestedPostParams {
    /// Unique identifier for the target direct messages chat
    pub chat_id: i64,
    /// Identifier of a suggested post message to decline
    pub message_id: i64,
    /// Comment for the creator of the suggested post; 0-128 characters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

impl DeclineSuggestedPostParams {
    /// Construct with the required parameters: `chat_id`, `message_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<i64>, message_id: impl Into<i64>) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_id: message_id.into(),
            comment: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn comment(mut self, value: impl Into<String>) -> Self {
        self.comment = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`deleteAllMessageReactions`](https://core.telegram.org/bots/api#deleteallmessagereactions).
///
/// Use this method to remove up to 10000 recent reactions in a group or a supergroup chat added by a
/// given user or chat. The bot must have the 'can_delete_messages' administrator right in the chat.
/// Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeleteAllMessageReactionsParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Identifier of the user whose reactions will be removed, if the reactions were added by a user
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<i64>,
    /// Identifier of the chat whose reactions will be removed, if the reactions were added by a chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor_chat_id: Option<i64>,
}

impl DeleteAllMessageReactionsParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id: None,
            actor_chat_id: None,
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn user_id(mut self, value: impl Into<i64>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn actor_chat_id(mut self, value: impl Into<i64>) -> Self {
        self.actor_chat_id = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`deleteBusinessMessages`](https://core.telegram.org/bots/api#deletebusinessmessages).
///
/// Delete messages on behalf of a business account. Requires the can_delete_sent_messages business
/// bot right to delete messages sent by the bot itself, or the can_delete_all_messages business bot
/// right to delete any message. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct DeleteBusinessMessagesParams {
    /// Unique identifier of the business connection on behalf of which to delete the messages
    pub business_connection_id: String,
    /// A JSON-serialized list of 1-100 identifiers of messages to delete. All messages must be from the
    /// same chat. See deleteMessage for limitations on which messages can be deleted.
    pub message_ids: Vec<i64>,
}

impl DeleteBusinessMessagesParams {
    /// Construct with the required parameters: `business_connection_id`, `message_ids`.
    #[must_use]
    pub fn new(business_connection_id: impl Into<String>, message_ids: Vec<i64>) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            message_ids,
        }
    }
}

/// Parameters for Telegram [`deleteChatPhoto`](https://core.telegram.org/bots/api#deletechatphoto).
///
/// Use this method to delete a chat photo. Photos can't be changed for private chats. The bot must be
/// an administrator in the chat for this to work and must have the appropriate administrator rights.
/// Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeleteChatPhotoParams {
    /// Unique identifier for the target chat or username of the target channel in the format @username
    pub chat_id: crate::chat_id::ChatId,
}

impl DeleteChatPhotoParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

/// Parameters for Telegram [`deleteChatStickerSet`](https://core.telegram.org/bots/api#deletechatstickerset).
///
/// Use this method to delete a group sticker set from a supergroup. The bot must be an administrator
/// in the chat for this to work and must have the appropriate administrator rights. Use the field
/// can_set_sticker_set optionally returned in getChat requests to check if the bot can use this
/// method. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeleteChatStickerSetParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
}

impl DeleteChatStickerSetParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

/// Parameters for Telegram [`deleteEphemeralMessage`](https://core.telegram.org/bots/api#deleteephemeralmessage).
///
/// Use this method to delete an ephemeral message. Note that it is not guaranteed that the user will
/// receive the message deletion event, especially if they are offline. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeleteEphemeralMessageParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Identifier of the user who received the message
    pub receiver_user_id: i64,
    /// Identifier of the ephemeral message to delete
    pub ephemeral_message_id: i64,
}

impl DeleteEphemeralMessageParams {
    /// Construct with the required parameters: `chat_id`, `receiver_user_id`, `ephemeral_message_id`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        receiver_user_id: impl Into<i64>,
        ephemeral_message_id: impl Into<i64>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            receiver_user_id: receiver_user_id.into(),
            ephemeral_message_id: ephemeral_message_id.into(),
        }
    }
}

/// Parameters for Telegram [`deleteForumTopic`](https://core.telegram.org/bots/api#deleteforumtopic).
///
/// Use this method to delete a forum topic along with all its messages in a forum supergroup chat or
/// a private chat with a user. In the case of a supergroup chat the bot must be an administrator in
/// the chat for this to work and must have the can_delete_messages administrator rights. Returns True
/// on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeleteForumTopicParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread of the forum topic
    pub message_thread_id: i64,
}

impl DeleteForumTopicParams {
    /// Construct with the required parameters: `chat_id`, `message_thread_id`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        message_thread_id: impl Into<i64>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id: message_thread_id.into(),
        }
    }
}

/// Parameters for Telegram [`deleteMessage`](https://core.telegram.org/bots/api#deletemessage).
///
/// Use this method to delete a message, including service messages, with the following limitations: -
/// A message can only be deleted if it was sent less than 48 hours ago. - Service messages about a
/// supergroup, channel, or forum topic creation can't be deleted. - A dice message in a private chat
/// can only be deleted if it was sent more than 24 hours ago. - Bots can delete outgoing messages in
/// private chats, groups, and supergroups. - Bots can delete incoming messages in private chats. -
/// Bots granted can_post_messages permissions can delete outgoing messages in channels. - If the bot
/// is an administrator of a group, it can delete any message there. - If the bot has
/// can_delete_messages administrator right in a supergroup or a channel, it can delete any message
/// there. - If the bot has can_manage_direct_messages administrator right in a channel, it can delete
/// any message in the corresponding direct messages chat. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeleteMessageParams {
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Identifier of the message to delete
    pub message_id: i64,
}

impl DeleteMessageParams {
    /// Construct with the required parameters: `chat_id`, `message_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, message_id: impl Into<i64>) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_id: message_id.into(),
        }
    }
}

/// Parameters for Telegram [`deleteMessageReaction`](https://core.telegram.org/bots/api#deletemessagereaction).
///
/// Use this method to remove a reaction from a message in a group or a supergroup chat. The bot must
/// have the 'can_delete_messages' administrator right in the chat. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeleteMessageReactionParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Identifier of the target message
    pub message_id: i64,
    /// Identifier of the user whose reaction will be removed, if the reaction was added by a user
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<i64>,
    /// Identifier of the chat whose reaction will be removed, if the reaction was added by a chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor_chat_id: Option<i64>,
}

impl DeleteMessageReactionParams {
    /// Construct with the required parameters: `chat_id`, `message_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, message_id: impl Into<i64>) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_id: message_id.into(),
            user_id: None,
            actor_chat_id: None,
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn user_id(mut self, value: impl Into<i64>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn actor_chat_id(mut self, value: impl Into<i64>) -> Self {
        self.actor_chat_id = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`deleteMessages`](https://core.telegram.org/bots/api#deletemessages).
///
/// Use this method to delete multiple messages simultaneously. If some of the specified messages
/// can't be found, they are skipped. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeleteMessagesParams {
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// A JSON-serialized list of 1-100 identifiers of messages to delete. See deleteMessage for
    /// limitations on which messages can be deleted.
    pub message_ids: Vec<i64>,
}

impl DeleteMessagesParams {
    /// Construct with the required parameters: `chat_id`, `message_ids`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, message_ids: Vec<i64>) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_ids,
        }
    }
}

/// Parameters for Telegram [`deleteMyCommands`](https://core.telegram.org/bots/api#deletemycommands).
///
/// Use this method to delete the list of the bot's commands for the given scope and user language.
/// After deletion, higher level commands will be shown to affected users. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct DeleteMyCommandsParams {
    /// A JSON-serialized object, describing scope of users for which the commands are relevant. Defaults
    /// to BotCommandScopeDefault .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<BotCommandScope>,
    /// A two-letter ISO 639-1 language code. If empty, commands will be applied to all users from the
    /// given scope, for whose language there are no dedicated commands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
}

impl DeleteMyCommandsParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            scope: None,
            language_code: None,
        }
    }

    /// Sets `BotCommandScope`.
    #[must_use]
    pub fn scope(mut self, value: BotCommandScope) -> Self {
        self.scope = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`deleteStickerFromSet`](https://core.telegram.org/bots/api#deletestickerfromset).
///
/// Use this method to delete a sticker from a set created by the bot. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct DeleteStickerFromSetParams {
    /// File identifier of the sticker
    pub sticker: String,
}

impl DeleteStickerFromSetParams {
    /// Construct with the required parameters: `sticker`.
    #[must_use]
    pub fn new(sticker: impl Into<String>) -> Self {
        Self {
            sticker: sticker.into(),
        }
    }
}

/// Parameters for Telegram [`deleteStickerSet`](https://core.telegram.org/bots/api#deletestickerset).
///
/// Use this method to delete a sticker set that was created by the bot. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct DeleteStickerSetParams {
    /// Sticker set name
    pub name: String,
}

impl DeleteStickerSetParams {
    /// Construct with the required parameters: `name`.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

/// Parameters for Telegram [`deleteStory`](https://core.telegram.org/bots/api#deletestory).
///
/// Deletes a story previously posted by the bot on behalf of a managed business account. Requires the
/// can_manage_stories business bot right. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct DeleteStoryParams {
    /// Unique identifier of the business connection
    pub business_connection_id: String,
    /// Unique identifier of the story to delete
    pub story_id: i64,
}

impl DeleteStoryParams {
    /// Construct with the required parameters: `business_connection_id`, `story_id`.
    #[must_use]
    pub fn new(business_connection_id: impl Into<String>, story_id: impl Into<i64>) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            story_id: story_id.into(),
        }
    }
}

/// Parameters for Telegram [`deleteWebhook`](https://core.telegram.org/bots/api#deletewebhook).
///
/// Use this method to remove webhook integration if you decide to switch back to getUpdates . Returns
/// True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct DeleteWebhookParams {
    /// Pass True to drop all pending updates
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drop_pending_updates: Option<bool>,
}

impl DeleteWebhookParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            drop_pending_updates: None,
        }
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn drop_pending_updates(mut self, value: bool) -> Self {
        self.drop_pending_updates = Some(value);
        self
    }
}

/// Parameters for Telegram [`editChatInviteLink`](https://core.telegram.org/bots/api#editchatinvitelink).
///
/// Use this method to edit a non-primary invite link created by the bot. The bot must be an
/// administrator in the chat for this to work and must have the appropriate administrator rights.
/// Returns the edited invite link as a ChatInviteLink object.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EditChatInviteLinkParams {
    /// Unique identifier for the target chat or username of the target channel in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// The invite link to edit
    pub invite_link: String,
    /// Invite link name; 0-32 characters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Point in time (Unix timestamp) when the link will expire
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_date: Option<i64>,
    /// The maximum number of users that can be members of the chat simultaneously after joining the chat
    /// via this invite link; 1-99999
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_limit: Option<i64>,
    /// True , if users joining the chat via the link need to be approved by chat administrators. If True
    /// , member_limit can't be specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creates_join_request: Option<bool>,
}

impl EditChatInviteLinkParams {
    /// Construct with the required parameters: `chat_id`, `invite_link`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, invite_link: impl Into<String>) -> Self {
        Self {
            chat_id: chat_id.into(),
            invite_link: invite_link.into(),
            name: None,
            expire_date: None,
            member_limit: None,
            creates_join_request: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn expire_date(mut self, value: impl Into<i64>) -> Self {
        self.expire_date = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn member_limit(mut self, value: impl Into<i64>) -> Self {
        self.member_limit = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn creates_join_request(mut self, value: bool) -> Self {
        self.creates_join_request = Some(value);
        self
    }
}

/// Parameters for Telegram [`editChatSubscriptionInviteLink`](https://core.telegram.org/bots/api#editchatsubscriptioninvitelink).
///
/// Use this method to edit a subscription invite link created by the bot. The bot must have the
/// can_invite_users administrator rights. Returns the edited invite link as a ChatInviteLink object.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EditChatSubscriptionInviteLinkParams {
    /// Unique identifier for the target chat or username of the target channel in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// The invite link to edit
    pub invite_link: String,
    /// Invite link name; 0-32 characters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl EditChatSubscriptionInviteLinkParams {
    /// Construct with the required parameters: `chat_id`, `invite_link`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, invite_link: impl Into<String>) -> Self {
        Self {
            chat_id: chat_id.into(),
            invite_link: invite_link.into(),
            name: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`editEphemeralMessageCaption`](https://core.telegram.org/bots/api#editephemeralmessagecaption).
///
/// Use this method to edit the caption of an ephemeral message. Note that it is not guaranteed that
/// the user will receive the message edit event, especially if they are offline. On success, True is
/// returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EditEphemeralMessageCaptionParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Identifier of the user who received the message
    pub receiver_user_id: i64,
    /// Identifier of the ephemeral message to edit
    pub ephemeral_message_id: i64,
    /// New caption of the message, 0-1024 characters after entities parsing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Mode for parsing entities in the message caption. See formatting options for more details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Pass True if the caption must be shown above the message media. Supported only for animation,
    /// photo and video messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// A JSON-serialized object for an inline keyboard
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
}

impl EditEphemeralMessageCaptionParams {
    /// Construct with the required parameters: `chat_id`, `receiver_user_id`, `ephemeral_message_id`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        receiver_user_id: impl Into<i64>,
        ephemeral_message_id: impl Into<i64>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            receiver_user_id: receiver_user_id.into(),
            ephemeral_message_id: ephemeral_message_id.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<String>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn caption_entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.caption_entities = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup`.
    #[must_use]
    pub fn reply_markup(mut self, value: InlineKeyboardMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`editEphemeralMessageMedia`](https://core.telegram.org/bots/api#editephemeralmessagemedia).
///
/// Use this method to edit the media of an ephemeral message. Note that it is not guaranteed that the
/// user will receive the message edit event, especially if they are offline. On success, True is
/// returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EditEphemeralMessageMediaParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Identifier of the user who received the message
    pub receiver_user_id: i64,
    /// Identifier of the ephemeral message to edit
    pub ephemeral_message_id: i64,
    /// A JSON-serialized object for the new media content of the message
    pub media: InputMedia,
    /// A JSON-serialized object for an inline keyboard
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
}

impl EditEphemeralMessageMediaParams {
    /// Construct with the required parameters: `chat_id`, `receiver_user_id`, `ephemeral_message_id`, `media`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        receiver_user_id: impl Into<i64>,
        ephemeral_message_id: impl Into<i64>,
        media: InputMedia,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            receiver_user_id: receiver_user_id.into(),
            ephemeral_message_id: ephemeral_message_id.into(),
            media,
            reply_markup: None,
        }
    }

    /// Sets `InlineKeyboardMarkup`.
    #[must_use]
    pub fn reply_markup(mut self, value: InlineKeyboardMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`editEphemeralMessageReplyMarkup`](https://core.telegram.org/bots/api#editephemeralmessagereplymarkup).
///
/// Use this method to edit only the reply markup of an ephemeral message. Note that it is not
/// guaranteed that the user will receive the message edit event, especially if they are offline. On
/// success, True is returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EditEphemeralMessageReplyMarkupParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Identifier of the user who received the message
    pub receiver_user_id: i64,
    /// Identifier of the ephemeral message to edit
    pub ephemeral_message_id: i64,
    /// A JSON-serialized object for an inline keyboard
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
}

impl EditEphemeralMessageReplyMarkupParams {
    /// Construct with the required parameters: `chat_id`, `receiver_user_id`, `ephemeral_message_id`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        receiver_user_id: impl Into<i64>,
        ephemeral_message_id: impl Into<i64>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            receiver_user_id: receiver_user_id.into(),
            ephemeral_message_id: ephemeral_message_id.into(),
            reply_markup: None,
        }
    }

    /// Sets `InlineKeyboardMarkup`.
    #[must_use]
    pub fn reply_markup(mut self, value: InlineKeyboardMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`editEphemeralMessageText`](https://core.telegram.org/bots/api#editephemeralmessagetext).
///
/// Use this method to edit an ephemeral text or rich message. Note that it is not guaranteed that the
/// user will receive the message edit event, especially if they are offline. On success, True is
/// returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EditEphemeralMessageTextParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Identifier of the user who received the message
    pub receiver_user_id: i64,
    /// Identifier of the ephemeral message to edit
    pub ephemeral_message_id: i64,
    /// New text of the message, 1-4096 characters after entity parsing; required if rich_message isn't
    /// specified
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Mode for parsing entities in the message text. See formatting options for more details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in message text, which can be specified
    /// instead of parse_mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<MessageEntity>>,
    /// New rich content of the message; required if text isn't specified
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rich_message: Option<InputRichMessage>,
    /// Link preview generation options for the message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_preview_options: Option<LinkPreviewOptions>,
    /// A JSON-serialized object for an inline keyboard
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
}

impl EditEphemeralMessageTextParams {
    /// Construct with the required parameters: `chat_id`, `receiver_user_id`, `ephemeral_message_id`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        receiver_user_id: impl Into<i64>,
        ephemeral_message_id: impl Into<i64>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            receiver_user_id: receiver_user_id.into(),
            ephemeral_message_id: ephemeral_message_id.into(),
            text: None,
            parse_mode: None,
            entities: None,
            rich_message: None,
            link_preview_options: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<String>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.entities = Some(value);
        self
    }

    /// Sets `InputRichMessage`.
    #[must_use]
    pub fn rich_message(mut self, value: InputRichMessage) -> Self {
        self.rich_message = Some(value);
        self
    }

    /// Sets `LinkPreviewOptions`.
    #[must_use]
    pub fn link_preview_options(mut self, value: LinkPreviewOptions) -> Self {
        self.link_preview_options = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup`.
    #[must_use]
    pub fn reply_markup(mut self, value: InlineKeyboardMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`editForumTopic`](https://core.telegram.org/bots/api#editforumtopic).
///
/// Use this method to edit name and icon of a topic in a forum supergroup chat or a private chat with
/// a user. In the case of a supergroup chat the bot must be an administrator in the chat for this to
/// work and must have the can_manage_topics administrator rights, unless it is the creator of the
/// topic. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EditForumTopicParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread of the forum topic
    pub message_thread_id: i64,
    /// New topic name, 0-128 characters. If not specified or empty, the current name of the topic will be
    /// kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// New unique identifier of the custom emoji shown as the topic icon. Use getForumTopicIconStickers
    /// to get all allowed custom emoji identifiers. Pass an empty string to remove the icon. If not
    /// specified, the current icon will be kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_custom_emoji_id: Option<String>,
}

impl EditForumTopicParams {
    /// Construct with the required parameters: `chat_id`, `message_thread_id`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        message_thread_id: impl Into<i64>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id: message_thread_id.into(),
            name: None,
            icon_custom_emoji_id: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn icon_custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.icon_custom_emoji_id = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`editGeneralForumTopic`](https://core.telegram.org/bots/api#editgeneralforumtopic).
///
/// Use this method to edit the name of the 'General' topic in a forum supergroup chat. The bot must
/// be an administrator in the chat for this to work and must have the can_manage_topics administrator
/// rights. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EditGeneralForumTopicParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// New topic name, 1-128 characters
    pub name: String,
}

impl EditGeneralForumTopicParams {
    /// Construct with the required parameters: `chat_id`, `name`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, name: impl Into<String>) -> Self {
        Self {
            chat_id: chat_id.into(),
            name: name.into(),
        }
    }
}

/// Parameters for Telegram [`editMessageCaption`](https://core.telegram.org/bots/api#editmessagecaption).
///
/// Use this method to edit captions of messages. On success, if the edited message is not an inline
/// message, the edited Message is returned, otherwise True is returned. Note that business messages
/// that were not sent by the bot and do not contain an inline keyboard can only be edited within 48
/// hours from the time they were sent.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct EditMessageCaptionParams {
    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Required if inline_message_id is not specified. Unique identifier for the target chat or username
    /// of the target bot, supergroup or channel in the format @username .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_id: Option<crate::chat_id::ChatId>,
    /// Required if inline_message_id is not specified. Identifier of the message to edit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<i64>,
    /// Required if chat_id and message_id are not specified. Identifier of the inline message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
    /// New caption of the message, 0-1024 characters after entities parsing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Mode for parsing entities in the message caption. See formatting options for more details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Pass True if the caption must be shown above the message media. Supported only for animation,
    /// photo and video messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// A JSON-serialized object for an inline keyboard
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
}

impl EditMessageCaptionParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            business_connection_id: None,
            chat_id: None,
            message_id: None,
            inline_message_id: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer or String`.
    #[must_use]
    pub fn chat_id(mut self, value: impl Into<crate::chat_id::ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.message_id = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inline_message_id = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<String>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn caption_entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.caption_entities = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup`.
    #[must_use]
    pub fn reply_markup(mut self, value: InlineKeyboardMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`editMessageChecklist`](https://core.telegram.org/bots/api#editmessagechecklist).
///
/// Use this method to edit a checklist on behalf of a connected business account. On success, the
/// edited Message is returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EditMessageChecklistParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    pub business_connection_id: String,
    /// Unique identifier for the target chat or username of the target bot in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message
    pub message_id: i64,
    /// A JSON-serialized object for the new checklist
    pub checklist: InputChecklist,
    /// A JSON-serialized object for the new inline keyboard for the message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
}

impl EditMessageChecklistParams {
    /// Construct with the required parameters: `business_connection_id`, `chat_id`, `message_id`, `checklist`.
    #[must_use]
    pub fn new(
        business_connection_id: impl Into<String>,
        chat_id: impl Into<crate::chat_id::ChatId>,
        message_id: impl Into<i64>,
        checklist: InputChecklist,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            chat_id: chat_id.into(),
            message_id: message_id.into(),
            checklist,
            reply_markup: None,
        }
    }

    /// Sets `InlineKeyboardMarkup`.
    #[must_use]
    pub fn reply_markup(mut self, value: InlineKeyboardMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`editMessageLiveLocation`](https://core.telegram.org/bots/api#editmessagelivelocation).
///
/// Use this method to edit live location messages. A location can be edited until its live_period
/// expires or editing is explicitly disabled by a call to stopMessageLiveLocation . On success, if
/// the edited message is not an inline message, the edited Message is returned, otherwise True is
/// returned.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct EditMessageLiveLocationParams {
    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Required if inline_message_id is not specified. Unique identifier for the target chat or username
    /// of the target bot, supergroup or channel in the format @username .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_id: Option<crate::chat_id::ChatId>,
    /// Required if inline_message_id is not specified. Identifier of the message to edit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<i64>,
    /// Required if chat_id and message_id are not specified. Identifier of the inline message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
    /// Latitude of new location
    pub latitude: f64,
    /// Longitude of new location
    pub longitude: f64,
    /// New period in seconds during which the location can be updated, starting from the message send
    /// date. If 0x7FFFFFFF is specified, then the location can be updated forever. Otherwise, the new
    /// value must not exceed the current live_period by more than a day, and the live location expiration
    /// date must remain within the next 90 days. If not specified, then live_period remains unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live_period: Option<i64>,
    /// The radius of uncertainty for the location, measured in meters; 0-1500
    #[serde(skip_serializing_if = "Option::is_none")]
    pub horizontal_accuracy: Option<f64>,
    /// Direction in which the user is moving, in degrees. Must be between 1 and 360 if specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heading: Option<i64>,
    /// The maximum distance for proximity alerts about approaching another chat member, in meters. Must
    /// be between 1 and 100000 if specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proximity_alert_radius: Option<i64>,
    /// A JSON-serialized object for a new inline keyboard
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
}

impl EditMessageLiveLocationParams {
    /// Construct with the required parameters: `latitude`, `longitude`.
    #[must_use]
    pub fn new(latitude: impl Into<f64>, longitude: impl Into<f64>) -> Self {
        Self {
            business_connection_id: None,
            chat_id: None,
            message_id: None,
            inline_message_id: None,
            latitude: latitude.into(),
            longitude: longitude.into(),
            live_period: None,
            horizontal_accuracy: None,
            heading: None,
            proximity_alert_radius: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer or String`.
    #[must_use]
    pub fn chat_id(mut self, value: impl Into<crate::chat_id::ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.message_id = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inline_message_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn live_period(mut self, value: impl Into<i64>) -> Self {
        self.live_period = Some(value.into());
        self
    }

    /// Sets `Float`.
    #[must_use]
    pub fn horizontal_accuracy(mut self, value: impl Into<f64>) -> Self {
        self.horizontal_accuracy = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn heading(mut self, value: impl Into<i64>) -> Self {
        self.heading = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn proximity_alert_radius(mut self, value: impl Into<i64>) -> Self {
        self.proximity_alert_radius = Some(value.into());
        self
    }

    /// Sets `InlineKeyboardMarkup`.
    #[must_use]
    pub fn reply_markup(mut self, value: InlineKeyboardMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`editMessageMedia`](https://core.telegram.org/bots/api#editmessagemedia).
///
/// Use this method to edit animation, audio, document, live photo, photo, or video messages, or to
/// replace a text or a rich message with a media. If a message is part of a message album, then it
/// can be edited only to an audio for audio albums, only to a document for document albums and to a
/// photo, a live photo, or a video otherwise. When an inline message is edited, a new file can't be
/// uploaded; use a previously uploaded file via its file_id or specify a URL. On success, if the
/// edited message is not an inline message, the edited Message is returned, otherwise True is
/// returned. Note that business messages that were not sent by the bot and do not contain an inline
/// keyboard can only be edited within 48 hours from the time they were sent.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EditMessageMediaParams {
    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Required if inline_message_id is not specified. Unique identifier for the target chat or username
    /// of the target bot, supergroup or channel in the format @username .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_id: Option<crate::chat_id::ChatId>,
    /// Required if inline_message_id is not specified. Identifier of the message to edit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<i64>,
    /// Required if chat_id and message_id are not specified. Identifier of the inline message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
    /// A JSON-serialized object for the new media content of the message
    pub media: InputMedia,
    /// A JSON-serialized object for a new inline keyboard
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
}

impl EditMessageMediaParams {
    /// Construct with the required parameters: `media`.
    #[must_use]
    pub fn new(media: InputMedia) -> Self {
        Self {
            business_connection_id: None,
            chat_id: None,
            message_id: None,
            inline_message_id: None,
            media,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer or String`.
    #[must_use]
    pub fn chat_id(mut self, value: impl Into<crate::chat_id::ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.message_id = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inline_message_id = Some(value.into());
        self
    }

    /// Sets `InlineKeyboardMarkup`.
    #[must_use]
    pub fn reply_markup(mut self, value: InlineKeyboardMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`editMessageReplyMarkup`](https://core.telegram.org/bots/api#editmessagereplymarkup).
///
/// Use this method to edit only the reply markup of messages. On success, if the edited message is
/// not an inline message, the edited Message is returned, otherwise True is returned. Note that
/// business messages that were not sent by the bot and do not contain an inline keyboard can only be
/// edited within 48 hours from the time they were sent.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct EditMessageReplyMarkupParams {
    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Required if inline_message_id is not specified. Unique identifier for the target chat or username
    /// of the target bot, supergroup or channel in the format @username .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_id: Option<crate::chat_id::ChatId>,
    /// Required if inline_message_id is not specified. Identifier of the message to edit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<i64>,
    /// Required if chat_id and message_id are not specified. Identifier of the inline message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
    /// A JSON-serialized object for an inline keyboard
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
}

impl EditMessageReplyMarkupParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            business_connection_id: None,
            chat_id: None,
            message_id: None,
            inline_message_id: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer or String`.
    #[must_use]
    pub fn chat_id(mut self, value: impl Into<crate::chat_id::ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.message_id = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inline_message_id = Some(value.into());
        self
    }

    /// Sets `InlineKeyboardMarkup`.
    #[must_use]
    pub fn reply_markup(mut self, value: InlineKeyboardMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`editMessageText`](https://core.telegram.org/bots/api#editmessagetext).
///
/// Use this method to edit text, rich and game messages. On success, if the edited message is not an
/// inline message, the edited Message is returned, otherwise True is returned. Note that business
/// messages that were not sent by the bot and do not contain an inline keyboard can only be edited
/// within 48 hours from the time they were sent.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct EditMessageTextParams {
    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Required if inline_message_id is not specified. Unique identifier for the target chat or username
    /// of the target bot, supergroup or channel in the format @username .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_id: Option<crate::chat_id::ChatId>,
    /// Required if inline_message_id is not specified. Identifier of the message to edit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<i64>,
    /// Required if chat_id and message_id are not specified. Identifier of the inline message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
    /// New text of the message, 1-4096 characters after entity parsing; required if rich_message isn't
    /// specified
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Mode for parsing entities in the message text. See formatting options for more details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in message text, which can be specified
    /// instead of parse_mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<MessageEntity>>,
    /// Link preview generation options for the message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_preview_options: Option<LinkPreviewOptions>,
    /// New rich content of the message; required if text isn't specified. Direct upload of new files and
    /// explicit upload of files by a URL isn't supported when an inline message is edited.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rich_message: Option<InputRichMessage>,
    /// A JSON-serialized object for an inline keyboard
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
}

impl EditMessageTextParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            business_connection_id: None,
            chat_id: None,
            message_id: None,
            inline_message_id: None,
            text: None,
            parse_mode: None,
            entities: None,
            link_preview_options: None,
            rich_message: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer or String`.
    #[must_use]
    pub fn chat_id(mut self, value: impl Into<crate::chat_id::ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.message_id = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inline_message_id = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<String>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.entities = Some(value);
        self
    }

    /// Sets `LinkPreviewOptions`.
    #[must_use]
    pub fn link_preview_options(mut self, value: LinkPreviewOptions) -> Self {
        self.link_preview_options = Some(value);
        self
    }

    /// Sets `InputRichMessage`.
    #[must_use]
    pub fn rich_message(mut self, value: InputRichMessage) -> Self {
        self.rich_message = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup`.
    #[must_use]
    pub fn reply_markup(mut self, value: InlineKeyboardMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`editStory`](https://core.telegram.org/bots/api#editstory).
///
/// Edits a story previously posted by the bot on behalf of a managed business account. Requires the
/// can_manage_stories business bot right. Returns Story on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EditStoryParams {
    /// Unique identifier of the business connection
    pub business_connection_id: String,
    /// Unique identifier of the story to edit
    pub story_id: i64,
    /// Content of the story
    pub content: InputStoryContent,
    /// Caption of the story, 0-2048 characters after entities parsing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Mode for parsing entities in the story caption. See formatting options for more details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// A JSON-serialized list of clickable areas to be shown on the story
    #[serde(skip_serializing_if = "Option::is_none")]
    pub areas: Option<Vec<StoryArea>>,
}

impl EditStoryParams {
    /// Construct with the required parameters: `business_connection_id`, `story_id`, `content`.
    #[must_use]
    pub fn new(
        business_connection_id: impl Into<String>,
        story_id: impl Into<i64>,
        content: InputStoryContent,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            story_id: story_id.into(),
            content,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            areas: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<String>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn caption_entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.caption_entities = Some(value);
        self
    }

    /// Sets `Array of StoryArea`.
    #[must_use]
    pub fn areas(mut self, value: Vec<StoryArea>) -> Self {
        self.areas = Some(value);
        self
    }
}

/// Parameters for Telegram [`editUserStarSubscription`](https://core.telegram.org/bots/api#edituserstarsubscription).
///
/// Allows the bot to cancel or re-enable extension of a subscription paid in Telegram Stars. Returns
/// True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct EditUserStarSubscriptionParams {
    /// Identifier of the user whose subscription will be edited
    pub user_id: i64,
    /// Telegram payment identifier for the subscription
    pub telegram_payment_charge_id: String,
    /// Pass True to cancel extension of the user subscription; the subscription must be active up to the
    /// end of the current subscription period. Pass False to allow the user to re-enable a subscription
    /// that was previously canceled by the bot.
    pub is_canceled: bool,
}

impl EditUserStarSubscriptionParams {
    /// Construct with the required parameters: `user_id`, `telegram_payment_charge_id`, `is_canceled`.
    #[must_use]
    pub fn new(
        user_id: impl Into<i64>,
        telegram_payment_charge_id: impl Into<String>,
        is_canceled: bool,
    ) -> Self {
        Self {
            user_id: user_id.into(),
            telegram_payment_charge_id: telegram_payment_charge_id.into(),
            is_canceled,
        }
    }
}

/// Parameters for Telegram [`exportChatInviteLink`](https://core.telegram.org/bots/api#exportchatinvitelink).
///
/// Use this method to generate a new primary invite link for a chat; any previously generated primary
/// link is revoked. The bot must be an administrator in the chat for this to work and must have the
/// appropriate administrator rights. Returns the new invite link as String on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ExportChatInviteLinkParams {
    /// Unique identifier for the target chat or username of the target channel in the format @username
    pub chat_id: crate::chat_id::ChatId,
}

impl ExportChatInviteLinkParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

/// Parameters for Telegram [`forwardMessage`](https://core.telegram.org/bots/api#forwardmessage).
///
/// Use this method to forward messages of any kind. Service messages and messages with protected
/// content can't be forwarded. On success, the sent Message is returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ForwardMessageParams {
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the message will be forwarded; required if the
    /// message is forwarded to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// Unique identifier for the chat where the original message was sent (or username of the target bot,
    /// supergroup or channel in the format @username )
    pub from_chat_id: crate::chat_id::ChatId,
    /// New start timestamp for the forwarded video in the message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_start_timestamp: Option<i64>,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the forwarded message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; only available when forwarding
    /// to private chats
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_post_parameters: Option<SuggestedPostParameters>,
    /// Message identifier in the chat specified in from_chat_id
    pub message_id: i64,
}

impl ForwardMessageParams {
    /// Construct with the required parameters: `chat_id`, `from_chat_id`, `message_id`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        from_chat_id: impl Into<crate::chat_id::ChatId>,
        message_id: impl Into<i64>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            from_chat_id: from_chat_id.into(),
            video_start_timestamp: None,
            disable_notification: None,
            protect_content: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            message_id: message_id.into(),
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn video_start_timestamp(mut self, value: impl Into<i64>) -> Self {
        self.video_start_timestamp = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `SuggestedPostParameters`.
    #[must_use]
    pub fn suggested_post_parameters(mut self, value: SuggestedPostParameters) -> Self {
        self.suggested_post_parameters = Some(value);
        self
    }
}

/// Parameters for Telegram [`forwardMessages`](https://core.telegram.org/bots/api#forwardmessages).
///
/// Use this method to forward multiple messages of any kind. If some of the specified messages can't
/// be found or forwarded, they are skipped. Service messages and messages with protected content
/// can't be forwarded. Album grouping is kept for forwarded messages. On success, an Array of
/// MessageId of the sent messages is returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ForwardMessagesParams {
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the messages will be forwarded; required if the
    /// messages are forwarded to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// Unique identifier for the chat where the original messages were sent (or username of the target
    /// bot, supergroup or channel in the format @username )
    pub from_chat_id: crate::chat_id::ChatId,
    /// A JSON-serialized list of 1-100 identifiers of messages in the chat from_chat_id to forward. The
    /// identifiers must be specified in a strictly increasing order.
    pub message_ids: Vec<i64>,
    /// Sends the messages silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the forwarded messages from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
}

impl ForwardMessagesParams {
    /// Construct with the required parameters: `chat_id`, `from_chat_id`, `message_ids`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        from_chat_id: impl Into<crate::chat_id::ChatId>,
        message_ids: Vec<i64>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            from_chat_id: from_chat_id.into(),
            message_ids,
            disable_notification: None,
            protect_content: None,
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }
}

/// Parameters for Telegram [`getAvailableGifts`](https://core.telegram.org/bots/api#getavailablegifts).
///
/// Returns the list of gifts that can be sent by the bot to users and channel chats. Requires no
/// parameters. Returns a Gifts object.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetAvailableGiftsParams {}

impl GetAvailableGiftsParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {}
    }
}

/// Parameters for Telegram [`getBusinessAccountGifts`](https://core.telegram.org/bots/api#getbusinessaccountgifts).
///
/// Returns the gifts received and owned by a managed business account. Requires the
/// can_view_gifts_and_stars business bot right. Returns OwnedGifts on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetBusinessAccountGiftsParams {
    /// Unique identifier of the business connection
    pub business_connection_id: String,
    /// Pass True to exclude gifts that aren't saved to the account's profile page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_unsaved: Option<bool>,
    /// Pass True to exclude gifts that are saved to the account's profile page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_saved: Option<bool>,
    /// Pass True to exclude gifts that can be purchased an unlimited number of times
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_unlimited: Option<bool>,
    /// Pass True to exclude gifts that can be purchased a limited number of times and can be upgraded to
    /// unique
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_limited_upgradable: Option<bool>,
    /// Pass True to exclude gifts that can be purchased a limited number of times and can't be upgraded
    /// to unique
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_limited_non_upgradable: Option<bool>,
    /// Pass True to exclude unique gifts
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_unique: Option<bool>,
    /// Pass True to exclude gifts that were assigned from the TON blockchain and can't be resold or
    /// transferred in Telegram
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_from_blockchain: Option<bool>,
    /// Pass True to sort results by gift price instead of send date. Sorting is applied before
    /// pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_by_price: Option<bool>,
    /// Offset of the first entry to return as received from the previous request; use empty string to get
    /// the first chunk of results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<String>,
    /// The maximum number of gifts to be returned; 1-100. Defaults to 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetBusinessAccountGiftsParams {
    /// Construct with the required parameters: `business_connection_id`.
    #[must_use]
    pub fn new(business_connection_id: impl Into<String>) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            exclude_unsaved: None,
            exclude_saved: None,
            exclude_unlimited: None,
            exclude_limited_upgradable: None,
            exclude_limited_non_upgradable: None,
            exclude_unique: None,
            exclude_from_blockchain: None,
            sort_by_price: None,
            offset: None,
            limit: None,
        }
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn exclude_unsaved(mut self, value: bool) -> Self {
        self.exclude_unsaved = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn exclude_saved(mut self, value: bool) -> Self {
        self.exclude_saved = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn exclude_unlimited(mut self, value: bool) -> Self {
        self.exclude_unlimited = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn exclude_limited_upgradable(mut self, value: bool) -> Self {
        self.exclude_limited_upgradable = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn exclude_limited_non_upgradable(mut self, value: bool) -> Self {
        self.exclude_limited_non_upgradable = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn exclude_unique(mut self, value: bool) -> Self {
        self.exclude_unique = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn exclude_from_blockchain(mut self, value: bool) -> Self {
        self.exclude_from_blockchain = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn sort_by_price(mut self, value: bool) -> Self {
        self.sort_by_price = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn offset(mut self, value: impl Into<String>) -> Self {
        self.offset = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`getBusinessAccountStarBalance`](https://core.telegram.org/bots/api#getbusinessaccountstarbalance).
///
/// Returns the amount of Telegram Stars owned by a managed business account. Requires the
/// can_view_gifts_and_stars business bot right. Returns StarAmount on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetBusinessAccountStarBalanceParams {
    /// Unique identifier of the business connection
    pub business_connection_id: String,
}

impl GetBusinessAccountStarBalanceParams {
    /// Construct with the required parameters: `business_connection_id`.
    #[must_use]
    pub fn new(business_connection_id: impl Into<String>) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
        }
    }
}

/// Parameters for Telegram [`getBusinessConnection`](https://core.telegram.org/bots/api#getbusinessconnection).
///
/// Use this method to get information about the connection of the bot with a business account.
/// Returns a BusinessConnection object on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetBusinessConnectionParams {
    /// Unique identifier of the business connection
    pub business_connection_id: String,
}

impl GetBusinessConnectionParams {
    /// Construct with the required parameters: `business_connection_id`.
    #[must_use]
    pub fn new(business_connection_id: impl Into<String>) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
        }
    }
}

/// Parameters for Telegram [`getChat`](https://core.telegram.org/bots/api#getchat).
///
/// Use this method to get up-to-date information about the chat. Returns a ChatFullInfo object on
/// success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GetChatParams {
    /// Unique identifier for the target chat or username of the target supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
}

impl GetChatParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

/// Parameters for Telegram [`getChatAdministrators`](https://core.telegram.org/bots/api#getchatadministrators).
///
/// Use this method to get a list of administrators in a chat. Returns an Array of ChatMember objects.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GetChatAdministratorsParams {
    /// Unique identifier for the target chat or username of the target supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Pass True to additionally receive all bots that are administrators of the chat. By default, bots
    /// other than the current bot are omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_bots: Option<bool>,
}

impl GetChatAdministratorsParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
            return_bots: None,
        }
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn return_bots(mut self, value: bool) -> Self {
        self.return_bots = Some(value);
        self
    }
}

/// Parameters for Telegram [`getChatGifts`](https://core.telegram.org/bots/api#getchatgifts).
///
/// Returns the gifts owned by a chat. Returns OwnedGifts on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GetChatGiftsParams {
    /// Unique identifier for the target chat or username of the target channel in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Pass True to exclude gifts that aren't saved to the chat's profile page. Always True , unless the
    /// bot has the can_post_messages administrator right in the channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_unsaved: Option<bool>,
    /// Pass True to exclude gifts that are saved to the chat's profile page. Always False , unless the
    /// bot has the can_post_messages administrator right in the channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_saved: Option<bool>,
    /// Pass True to exclude gifts that can be purchased an unlimited number of times
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_unlimited: Option<bool>,
    /// Pass True to exclude gifts that can be purchased a limited number of times and can be upgraded to
    /// unique
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_limited_upgradable: Option<bool>,
    /// Pass True to exclude gifts that can be purchased a limited number of times and can't be upgraded
    /// to unique
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_limited_non_upgradable: Option<bool>,
    /// Pass True to exclude gifts that were assigned from the TON blockchain and can't be resold or
    /// transferred in Telegram
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_from_blockchain: Option<bool>,
    /// Pass True to exclude unique gifts
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_unique: Option<bool>,
    /// Pass True to sort results by gift price instead of send date. Sorting is applied before
    /// pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_by_price: Option<bool>,
    /// Offset of the first entry to return as received from the previous request; use an empty string to
    /// get the first chunk of results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<String>,
    /// The maximum number of gifts to be returned; 1-100. Defaults to 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetChatGiftsParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
            exclude_unsaved: None,
            exclude_saved: None,
            exclude_unlimited: None,
            exclude_limited_upgradable: None,
            exclude_limited_non_upgradable: None,
            exclude_from_blockchain: None,
            exclude_unique: None,
            sort_by_price: None,
            offset: None,
            limit: None,
        }
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn exclude_unsaved(mut self, value: bool) -> Self {
        self.exclude_unsaved = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn exclude_saved(mut self, value: bool) -> Self {
        self.exclude_saved = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn exclude_unlimited(mut self, value: bool) -> Self {
        self.exclude_unlimited = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn exclude_limited_upgradable(mut self, value: bool) -> Self {
        self.exclude_limited_upgradable = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn exclude_limited_non_upgradable(mut self, value: bool) -> Self {
        self.exclude_limited_non_upgradable = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn exclude_from_blockchain(mut self, value: bool) -> Self {
        self.exclude_from_blockchain = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn exclude_unique(mut self, value: bool) -> Self {
        self.exclude_unique = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn sort_by_price(mut self, value: bool) -> Self {
        self.sort_by_price = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn offset(mut self, value: impl Into<String>) -> Self {
        self.offset = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`getChatMember`](https://core.telegram.org/bots/api#getchatmember).
///
/// Use this method to get information about a member of a chat. The method is only guaranteed to work
/// for other users if the bot is an administrator in the chat. Returns a ChatMember object on
/// success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GetChatMemberParams {
    /// Unique identifier for the target chat or username of the target supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier of the target user
    pub user_id: i64,
}

impl GetChatMemberParams {
    /// Construct with the required parameters: `chat_id`, `user_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, user_id: impl Into<i64>) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id: user_id.into(),
        }
    }
}

/// Parameters for Telegram [`getChatMemberCount`](https://core.telegram.org/bots/api#getchatmembercount).
///
/// Use this method to get the number of members in a chat. Returns Integer on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GetChatMemberCountParams {
    /// Unique identifier for the target chat or username of the target supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
}

impl GetChatMemberCountParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

/// Parameters for Telegram [`getChatMenuButton`](https://core.telegram.org/bots/api#getchatmenubutton).
///
/// Use this method to get the current value of the bot's menu button in a private chat, or the
/// default menu button. Returns MenuButton on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetChatMenuButtonParams {
    /// Unique identifier for the target private chat. If not specified, the bot's default menu button
    /// will be returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_id: Option<i64>,
}

impl GetChatMenuButtonParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self { chat_id: None }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn chat_id(mut self, value: impl Into<i64>) -> Self {
        self.chat_id = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`getCustomEmojiStickers`](https://core.telegram.org/bots/api#getcustomemojistickers).
///
/// Use this method to get information about custom emoji stickers by their identifiers. Returns an
/// Array of Sticker objects.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetCustomEmojiStickersParams {
    /// A JSON-serialized list of custom emoji identifiers. At most 200 custom emoji identifiers can be
    /// specified.
    pub custom_emoji_ids: Vec<String>,
}

impl GetCustomEmojiStickersParams {
    /// Construct with the required parameters: `custom_emoji_ids`.
    #[must_use]
    pub fn new(custom_emoji_ids: Vec<String>) -> Self {
        Self { custom_emoji_ids }
    }
}

/// Parameters for Telegram [`getFile`](https://core.telegram.org/bots/api#getfile).
///
/// Use this method to get basic information about a file and prepare it for downloading. For the
/// moment, bots can download files of up to 20MB in size. On success, a File object is returned. The
/// file can then be downloaded via the link https://api.telegram.org/file/bot<token>/<file_path> ,
/// where <file_path> is taken from the response. It is guaranteed that the link will be valid for at
/// least 1 hour. When the link expires, a new one can be requested by calling getFile again.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetFileParams {
    /// File identifier to get information about
    pub file_id: String,
}

impl GetFileParams {
    /// Construct with the required parameters: `file_id`.
    #[must_use]
    pub fn new(file_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
        }
    }
}

/// Parameters for Telegram [`getForumTopicIconStickers`](https://core.telegram.org/bots/api#getforumtopiciconstickers).
///
/// Use this method to get custom emoji stickers, which can be used as a forum topic icon by any user.
/// Requires no parameters. Returns an Array of Sticker objects.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetForumTopicIconStickersParams {}

impl GetForumTopicIconStickersParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {}
    }
}

/// Parameters for Telegram [`getGameHighScores`](https://core.telegram.org/bots/api#getgamehighscores).
///
/// Use this method to get data for high score tables. Will return the score of the specified user and
/// several of their neighbors in a game. Returns an Array of GameHighScore objects.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetGameHighScoresParams {
    /// Target user id
    pub user_id: i64,
    /// Required if inline_message_id is not specified. Unique identifier for the target chat.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_id: Option<i64>,
    /// Required if inline_message_id is not specified. Identifier of the sent message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<i64>,
    /// Required if chat_id and message_id are not specified. Identifier of the inline message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
}

impl GetGameHighScoresParams {
    /// Construct with the required parameters: `user_id`.
    #[must_use]
    pub fn new(user_id: impl Into<i64>) -> Self {
        Self {
            user_id: user_id.into(),
            chat_id: None,
            message_id: None,
            inline_message_id: None,
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn chat_id(mut self, value: impl Into<i64>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.message_id = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inline_message_id = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`getManagedBotAccessSettings`](https://core.telegram.org/bots/api#getmanagedbotaccesssettings).
///
/// Use this method to get the access settings of a managed bot. Returns a BotAccessSettings object on
/// success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetManagedBotAccessSettingsParams {
    /// User identifier of the managed bot whose access settings will be returned
    pub user_id: i64,
}

impl GetManagedBotAccessSettingsParams {
    /// Construct with the required parameters: `user_id`.
    #[must_use]
    pub fn new(user_id: impl Into<i64>) -> Self {
        Self {
            user_id: user_id.into(),
        }
    }
}

/// Parameters for Telegram [`getManagedBotToken`](https://core.telegram.org/bots/api#getmanagedbottoken).
///
/// Use this method to get the token of a managed bot. Returns the token as String on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetManagedBotTokenParams {
    /// User identifier of the managed bot whose token will be returned
    pub user_id: i64,
}

impl GetManagedBotTokenParams {
    /// Construct with the required parameters: `user_id`.
    #[must_use]
    pub fn new(user_id: impl Into<i64>) -> Self {
        Self {
            user_id: user_id.into(),
        }
    }
}

/// Parameters for Telegram [`getMe`](https://core.telegram.org/bots/api#getme).
///
/// A simple method for testing your bot's authentication token. Requires no parameters. Returns basic
/// information about the bot in form of a User object.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetMeParams {}

impl GetMeParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {}
    }
}

/// Parameters for Telegram [`getMyCommands`](https://core.telegram.org/bots/api#getmycommands).
///
/// Use this method to get the current list of the bot's commands for the given scope and user
/// language. Returns an Array of BotCommand objects. If commands aren't set, an empty list is
/// returned.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetMyCommandsParams {
    /// A JSON-serialized object, describing scope of users. Defaults to BotCommandScopeDefault .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<BotCommandScope>,
    /// A two-letter ISO 639-1 language code or an empty string
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
}

impl GetMyCommandsParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            scope: None,
            language_code: None,
        }
    }

    /// Sets `BotCommandScope`.
    #[must_use]
    pub fn scope(mut self, value: BotCommandScope) -> Self {
        self.scope = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`getMyDefaultAdministratorRights`](https://core.telegram.org/bots/api#getmydefaultadministratorrights).
///
/// Use this method to get the current default administrator rights of the bot. Returns
/// ChatAdministratorRights on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetMyDefaultAdministratorRightsParams {
    /// Pass True to get default administrator rights of the bot in channels. Otherwise, default
    /// administrator rights of the bot for groups and supergroups will be returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub for_channels: Option<bool>,
}

impl GetMyDefaultAdministratorRightsParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self { for_channels: None }
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn for_channels(mut self, value: bool) -> Self {
        self.for_channels = Some(value);
        self
    }
}

/// Parameters for Telegram [`getMyDescription`](https://core.telegram.org/bots/api#getmydescription).
///
/// Use this method to get the current bot description for the given user language. Returns
/// BotDescription on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetMyDescriptionParams {
    /// A two-letter ISO 639-1 language code or an empty string
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
}

impl GetMyDescriptionParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            language_code: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`getMyName`](https://core.telegram.org/bots/api#getmyname).
///
/// Use this method to get the current bot name for the given user language. Returns BotName on
/// success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetMyNameParams {
    /// A two-letter ISO 639-1 language code or an empty string
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
}

impl GetMyNameParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            language_code: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`getMyShortDescription`](https://core.telegram.org/bots/api#getmyshortdescription).
///
/// Use this method to get the current bot short description for the given user language. Returns
/// BotShortDescription on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetMyShortDescriptionParams {
    /// A two-letter ISO 639-1 language code or an empty string
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
}

impl GetMyShortDescriptionParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            language_code: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`getMyStarBalance`](https://core.telegram.org/bots/api#getmystarbalance).
///
/// A method to get the current Telegram Stars balance of the bot. Requires no parameters. On success,
/// returns a StarAmount object.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetMyStarBalanceParams {}

impl GetMyStarBalanceParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {}
    }
}

/// Parameters for Telegram [`getStarTransactions`](https://core.telegram.org/bots/api#getstartransactions).
///
/// Returns the bot's Telegram Star transactions in chronological order. On success, returns a
/// StarTransactions object.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetStarTransactionsParams {
    /// Number of transactions to skip in the response
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    /// The maximum number of transactions to be retrieved. Values between 1-100 are accepted. Defaults to
    /// 100\.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetStarTransactionsParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            offset: None,
            limit: None,
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn offset(mut self, value: impl Into<i64>) -> Self {
        self.offset = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`getStickerSet`](https://core.telegram.org/bots/api#getstickerset).
///
/// Use this method to get a sticker set. On success, a StickerSet object is returned.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetStickerSetParams {
    /// Name of the sticker set
    pub name: String,
}

impl GetStickerSetParams {
    /// Construct with the required parameters: `name`.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

/// Parameters for Telegram [`getUpdates`](https://core.telegram.org/bots/api#getupdates).
///
/// Use this method to receive incoming updates using long polling ( wiki ). Returns an Array of
/// Update objects.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetUpdatesParams {
    /// Identifier of the first update to be returned. Must be greater by one than the highest among the
    /// identifiers of previously received updates. By default, updates starting with the earliest
    /// unconfirmed update are returned. An update is considered confirmed as soon as getUpdates is called
    /// with an offset higher than its update_id . The negative offset can be specified to retrieve
    /// updates starting from -offset update from the end of the updates queue. All previous updates will
    /// be forgotten.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    /// Limits the number of updates to be retrieved. Values between 1-100 are accepted. Defaults to 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Timeout in seconds for long polling. Defaults to 0, i.e. usual short polling. Should be positive,
    /// short polling should be used for testing purposes only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<i64>,
    /// A JSON-serialized list of the update types you want your bot to receive. For example, specify
    /// ["message", "edited_channel_post", "callback_query"] to only receive updates of these types. See
    /// Update for a complete list of available update types. Specify an empty list to receive all update
    /// types except chat_member , message_reaction , and message_reaction_count (default). If not
    /// specified, the previous setting will be used. Please note that this parameter doesn't affect
    /// updates created before the call to getUpdates, so unwanted updates may be received for a short
    /// period of time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_updates: Option<Vec<String>>,
}

impl GetUpdatesParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            offset: None,
            limit: None,
            timeout: None,
            allowed_updates: None,
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn offset(mut self, value: impl Into<i64>) -> Self {
        self.offset = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn timeout(mut self, value: impl Into<i64>) -> Self {
        self.timeout = Some(value.into());
        self
    }

    /// Sets `Array of String`.
    #[must_use]
    pub fn allowed_updates(mut self, value: Vec<String>) -> Self {
        self.allowed_updates = Some(value);
        self
    }
}

/// Parameters for Telegram [`getUserChatBoosts`](https://core.telegram.org/bots/api#getuserchatboosts).
///
/// Use this method to get the list of boosts added to a chat by a user. Requires administrator rights
/// in the chat. Returns a UserChatBoosts object.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GetUserChatBoostsParams {
    /// Unique identifier for the chat or username of the channel in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier of the target user
    pub user_id: i64,
}

impl GetUserChatBoostsParams {
    /// Construct with the required parameters: `chat_id`, `user_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, user_id: impl Into<i64>) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id: user_id.into(),
        }
    }
}

/// Parameters for Telegram [`getUserGifts`](https://core.telegram.org/bots/api#getusergifts).
///
/// Returns the gifts owned and hosted by a user. Returns OwnedGifts on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetUserGiftsParams {
    /// Unique identifier of the user
    pub user_id: i64,
    /// Pass True to exclude gifts that can be purchased an unlimited number of times
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_unlimited: Option<bool>,
    /// Pass True to exclude gifts that can be purchased a limited number of times and can be upgraded to
    /// unique
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_limited_upgradable: Option<bool>,
    /// Pass True to exclude gifts that can be purchased a limited number of times and can't be upgraded
    /// to unique
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_limited_non_upgradable: Option<bool>,
    /// Pass True to exclude gifts that were assigned from the TON blockchain and can't be resold or
    /// transferred in Telegram
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_from_blockchain: Option<bool>,
    /// Pass True to exclude unique gifts
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_unique: Option<bool>,
    /// Pass True to sort results by gift price instead of send date. Sorting is applied before
    /// pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_by_price: Option<bool>,
    /// Offset of the first entry to return as received from the previous request; use an empty string to
    /// get the first chunk of results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<String>,
    /// The maximum number of gifts to be returned; 1-100. Defaults to 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetUserGiftsParams {
    /// Construct with the required parameters: `user_id`.
    #[must_use]
    pub fn new(user_id: impl Into<i64>) -> Self {
        Self {
            user_id: user_id.into(),
            exclude_unlimited: None,
            exclude_limited_upgradable: None,
            exclude_limited_non_upgradable: None,
            exclude_from_blockchain: None,
            exclude_unique: None,
            sort_by_price: None,
            offset: None,
            limit: None,
        }
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn exclude_unlimited(mut self, value: bool) -> Self {
        self.exclude_unlimited = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn exclude_limited_upgradable(mut self, value: bool) -> Self {
        self.exclude_limited_upgradable = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn exclude_limited_non_upgradable(mut self, value: bool) -> Self {
        self.exclude_limited_non_upgradable = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn exclude_from_blockchain(mut self, value: bool) -> Self {
        self.exclude_from_blockchain = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn exclude_unique(mut self, value: bool) -> Self {
        self.exclude_unique = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn sort_by_price(mut self, value: bool) -> Self {
        self.sort_by_price = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn offset(mut self, value: impl Into<String>) -> Self {
        self.offset = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`getUserPersonalChatMessages`](https://core.telegram.org/bots/api#getuserpersonalchatmessages).
///
/// Use this method to get the last messages from the personal chat (i.e., the chat currently added to
/// their profile) of a given user. On success, an Array of Message objects is returned.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetUserPersonalChatMessagesParams {
    /// Unique identifier for the target user
    pub user_id: i64,
    /// The maximum number of messages to return; 1-20
    pub limit: i64,
}

impl GetUserPersonalChatMessagesParams {
    /// Construct with the required parameters: `user_id`, `limit`.
    #[must_use]
    pub fn new(user_id: impl Into<i64>, limit: impl Into<i64>) -> Self {
        Self {
            user_id: user_id.into(),
            limit: limit.into(),
        }
    }
}

/// Parameters for Telegram [`getUserProfileAudios`](https://core.telegram.org/bots/api#getuserprofileaudios).
///
/// Use this method to get a list of profile audios for a user. Returns a UserProfileAudios object.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetUserProfileAudiosParams {
    /// Unique identifier of the target user
    pub user_id: i64,
    /// Sequential number of the first audio to be returned. By default, all audios are returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    /// Limits the number of audios to be retrieved. Values between 1-100 are accepted. Defaults to 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetUserProfileAudiosParams {
    /// Construct with the required parameters: `user_id`.
    #[must_use]
    pub fn new(user_id: impl Into<i64>) -> Self {
        Self {
            user_id: user_id.into(),
            offset: None,
            limit: None,
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn offset(mut self, value: impl Into<i64>) -> Self {
        self.offset = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`getUserProfilePhotos`](https://core.telegram.org/bots/api#getuserprofilephotos).
///
/// Use this method to get a list of profile pictures for a user. Returns a UserProfilePhotos object.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetUserProfilePhotosParams {
    /// Unique identifier of the target user
    pub user_id: i64,
    /// Sequential number of the first photo to be returned. By default, all photos are returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    /// Limits the number of photos to be retrieved. Values between 1-100 are accepted. Defaults to 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetUserProfilePhotosParams {
    /// Construct with the required parameters: `user_id`.
    #[must_use]
    pub fn new(user_id: impl Into<i64>) -> Self {
        Self {
            user_id: user_id.into(),
            offset: None,
            limit: None,
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn offset(mut self, value: impl Into<i64>) -> Self {
        self.offset = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`getWebhookInfo`](https://core.telegram.org/bots/api#getwebhookinfo).
///
/// Use this method to get current webhook status. Requires no parameters. On success, returns a
/// WebhookInfo object. If the bot is using getUpdates , will return an object with the url field
/// empty.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GetWebhookInfoParams {}

impl GetWebhookInfoParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {}
    }
}

/// Parameters for Telegram [`giftPremiumSubscription`](https://core.telegram.org/bots/api#giftpremiumsubscription).
///
/// Gifts a Telegram Premium subscription to the given user. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GiftPremiumSubscriptionParams {
    /// Unique identifier of the target user who will receive a Telegram Premium subscription
    pub user_id: i64,
    /// Number of months the Telegram Premium subscription will be active for the user; must be one of 3,
    /// 6, or 12
    pub month_count: i64,
    /// Number of Telegram Stars to pay for the Telegram Premium subscription; must be 1000 for 3 months,
    /// 1500 for 6 months, and 2500 for 12 months
    pub star_count: i64,
    /// Text that will be shown along with the service message about the subscription; 0-128 characters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Mode for parsing entities in the text. See formatting options for more details. Entities other
    /// than “bold”, “italic”, “underline”, “strikethrough”, “spoiler”, “custom_emoji”, and “date_time”
    /// are ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in the gift text. It can be specified
    /// instead of text_parse_mode . Entities other than “bold”, “italic”, “underline”, “strikethrough”,
    /// “spoiler”, “custom_emoji”, and “date_time” are ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_entities: Option<Vec<MessageEntity>>,
}

impl GiftPremiumSubscriptionParams {
    /// Construct with the required parameters: `user_id`, `month_count`, `star_count`.
    #[must_use]
    pub fn new(
        user_id: impl Into<i64>,
        month_count: impl Into<i64>,
        star_count: impl Into<i64>,
    ) -> Self {
        Self {
            user_id: user_id.into(),
            month_count: month_count.into(),
            star_count: star_count.into(),
            text: None,
            text_parse_mode: None,
            text_entities: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn text_parse_mode(mut self, value: impl Into<String>) -> Self {
        self.text_parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn text_entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.text_entities = Some(value);
        self
    }
}

/// Parameters for Telegram [`hideGeneralForumTopic`](https://core.telegram.org/bots/api#hidegeneralforumtopic).
///
/// Use this method to hide the 'General' topic in a forum supergroup chat. The bot must be an
/// administrator in the chat for this to work and must have the can_manage_topics administrator
/// rights. The topic will be automatically closed if it was open. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HideGeneralForumTopicParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
}

impl HideGeneralForumTopicParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

/// Parameters for Telegram [`leaveChat`](https://core.telegram.org/bots/api#leavechat).
///
/// Use this method for your bot to leave a group, supergroup or channel. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LeaveChatParams {
    /// Unique identifier for the target chat or username of the target supergroup or channel in the
    /// format @username . Channel direct messages chats aren't supported; leave the corresponding channel
    /// instead.
    pub chat_id: crate::chat_id::ChatId,
}

impl LeaveChatParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

/// Parameters for Telegram [`logOut`](https://core.telegram.org/bots/api#logout).
///
/// Use this method to log out from the cloud Bot API server before launching the bot locally. You
/// must log out the bot before running it locally, otherwise there is no guarantee that the bot will
/// receive updates. After a successful call, you can immediately log in on a local server, but will
/// not be able to log in back to the cloud Bot API server for 10 minutes. Returns True on success.
/// Requires no parameters.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct LogOutParams {}

impl LogOutParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {}
    }
}

/// Parameters for Telegram [`pinChatMessage`](https://core.telegram.org/bots/api#pinchatmessage).
///
/// Use this method to add a message to the list of pinned messages in a chat. In private chats and
/// channel direct messages chats, all non-service messages can be pinned. Conversely, the bot must be
/// an administrator with the 'can_pin_messages' right or the 'can_edit_messages' right to pin
/// messages in groups and channels respectively. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PinChatMessageParams {
    /// Unique identifier of the business connection on behalf of which the message will be pinned
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target channel in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Identifier of a message to pin
    pub message_id: i64,
    /// Pass True if it is not necessary to send a notification to all chat members about the new pinned
    /// message. Notifications are always disabled in channels and private chats.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
}

impl PinChatMessageParams {
    /// Construct with the required parameters: `chat_id`, `message_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, message_id: impl Into<i64>) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_id: message_id.into(),
            disable_notification: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }
}

/// Parameters for Telegram [`postStory`](https://core.telegram.org/bots/api#poststory).
///
/// Posts a story on behalf of a managed business account. Requires the can_manage_stories business
/// bot right. Returns Story on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PostStoryParams {
    /// Unique identifier of the business connection
    pub business_connection_id: String,
    /// Content of the story
    pub content: InputStoryContent,
    /// Period after which the story is moved to the archive, in seconds; must be one of 6 * 3600 , 12 *
    /// 3600 , 86400 , or 2 * 86400
    pub active_period: i64,
    /// Caption of the story, 0-2048 characters after entities parsing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Mode for parsing entities in the story caption. See formatting options for more details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// A JSON-serialized list of clickable areas to be shown on the story
    #[serde(skip_serializing_if = "Option::is_none")]
    pub areas: Option<Vec<StoryArea>>,
    /// Pass True to keep the story accessible after it expires
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_to_chat_page: Option<bool>,
    /// Pass True if the content of the story must be protected from forwarding and screenshotting
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
}

impl PostStoryParams {
    /// Construct with the required parameters: `business_connection_id`, `content`, `active_period`.
    #[must_use]
    pub fn new(
        business_connection_id: impl Into<String>,
        content: InputStoryContent,
        active_period: impl Into<i64>,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            content,
            active_period: active_period.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            areas: None,
            post_to_chat_page: None,
            protect_content: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<String>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn caption_entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.caption_entities = Some(value);
        self
    }

    /// Sets `Array of StoryArea`.
    #[must_use]
    pub fn areas(mut self, value: Vec<StoryArea>) -> Self {
        self.areas = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn post_to_chat_page(mut self, value: bool) -> Self {
        self.post_to_chat_page = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }
}

/// Parameters for Telegram [`promoteChatMember`](https://core.telegram.org/bots/api#promotechatmember).
///
/// Use this method to promote or demote a user in a supergroup or a channel. The bot must be an
/// administrator in the chat for this to work and must have the appropriate administrator rights.
/// Pass False for all boolean parameters to demote a user. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PromoteChatMemberParams {
    /// Unique identifier for the target chat or username of the target channel in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier of the target user
    pub user_id: i64,
    /// Pass True if the administrator's presence in the chat is hidden
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_anonymous: Option<bool>,
    /// Pass True if the administrator can access the chat event log, get boost list, see hidden
    /// supergroup and channel members, report spam messages, ignore slow mode, and send messages to the
    /// chat without paying Telegram Stars. Implied by any other administrator privilege.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_manage_chat: Option<bool>,
    /// Pass True if the administrator can delete messages of other users
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_delete_messages: Option<bool>,
    /// Pass True if the administrator can manage video chats
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_manage_video_chats: Option<bool>,
    /// Pass True if the administrator can restrict, ban or unban chat members, or access supergroup
    /// statistics. For backward compatibility, defaults to True for promotions of channel administrators.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_restrict_members: Option<bool>,
    /// Pass True if the administrator can add new administrators with a subset of their own privileges or
    /// demote administrators that they have promoted, directly or indirectly (promoted by administrators
    /// that were appointed by him)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_promote_members: Option<bool>,
    /// Pass True if the administrator can change chat title, photo and other settings
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_change_info: Option<bool>,
    /// Pass True if the administrator can invite new users to the chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_invite_users: Option<bool>,
    /// Pass True if the administrator can post stories to the chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_post_stories: Option<bool>,
    /// Pass True if the administrator can edit stories posted by other users, post stories to the chat
    /// page, pin chat stories, and access the chat's story archive
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_edit_stories: Option<bool>,
    /// Pass True if the administrator can delete stories posted by other users
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_delete_stories: Option<bool>,
    /// Pass True if the administrator can post messages in the channel, approve suggested posts, or
    /// access channel statistics; for channels only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_post_messages: Option<bool>,
    /// Pass True if the administrator can edit messages of other users and can pin messages; for channels
    /// only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_edit_messages: Option<bool>,
    /// Pass True if the administrator can pin messages; for supergroups only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_pin_messages: Option<bool>,
    /// Pass True if the user is allowed to create, rename, close, and reopen forum topics; for
    /// supergroups only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_manage_topics: Option<bool>,
    /// Pass True if the administrator can manage direct messages within the channel and decline suggested
    /// posts; for channels only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_manage_direct_messages: Option<bool>,
    /// Pass True if the administrator can edit the tags of regular members; for groups and supergroups
    /// only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_manage_tags: Option<bool>,
    /// Pass True if the administrator can manage chat welcome messages or directly send them in the case
    /// of bots
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_send_welcome_messages: Option<bool>,
}

impl PromoteChatMemberParams {
    /// Construct with the required parameters: `chat_id`, `user_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, user_id: impl Into<i64>) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id: user_id.into(),
            is_anonymous: None,
            can_manage_chat: None,
            can_delete_messages: None,
            can_manage_video_chats: None,
            can_restrict_members: None,
            can_promote_members: None,
            can_change_info: None,
            can_invite_users: None,
            can_post_stories: None,
            can_edit_stories: None,
            can_delete_stories: None,
            can_post_messages: None,
            can_edit_messages: None,
            can_pin_messages: None,
            can_manage_topics: None,
            can_manage_direct_messages: None,
            can_manage_tags: None,
            can_send_welcome_messages: None,
        }
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn is_anonymous(mut self, value: bool) -> Self {
        self.is_anonymous = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn can_manage_chat(mut self, value: bool) -> Self {
        self.can_manage_chat = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn can_delete_messages(mut self, value: bool) -> Self {
        self.can_delete_messages = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn can_manage_video_chats(mut self, value: bool) -> Self {
        self.can_manage_video_chats = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn can_restrict_members(mut self, value: bool) -> Self {
        self.can_restrict_members = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn can_promote_members(mut self, value: bool) -> Self {
        self.can_promote_members = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn can_change_info(mut self, value: bool) -> Self {
        self.can_change_info = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn can_invite_users(mut self, value: bool) -> Self {
        self.can_invite_users = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn can_post_stories(mut self, value: bool) -> Self {
        self.can_post_stories = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn can_edit_stories(mut self, value: bool) -> Self {
        self.can_edit_stories = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn can_delete_stories(mut self, value: bool) -> Self {
        self.can_delete_stories = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn can_post_messages(mut self, value: bool) -> Self {
        self.can_post_messages = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn can_edit_messages(mut self, value: bool) -> Self {
        self.can_edit_messages = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn can_pin_messages(mut self, value: bool) -> Self {
        self.can_pin_messages = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn can_manage_topics(mut self, value: bool) -> Self {
        self.can_manage_topics = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn can_manage_direct_messages(mut self, value: bool) -> Self {
        self.can_manage_direct_messages = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn can_manage_tags(mut self, value: bool) -> Self {
        self.can_manage_tags = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn can_send_welcome_messages(mut self, value: bool) -> Self {
        self.can_send_welcome_messages = Some(value);
        self
    }
}

/// Parameters for Telegram [`readBusinessMessage`](https://core.telegram.org/bots/api#readbusinessmessage).
///
/// Marks incoming message as read on behalf of a business account. Requires the can_read_messages
/// business bot right. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct ReadBusinessMessageParams {
    /// Unique identifier of the business connection on behalf of which to read the message
    pub business_connection_id: String,
    /// Unique identifier of the chat in which the message was received. The chat must have been active in
    /// the last 24 hours.
    pub chat_id: i64,
    /// Unique identifier of the message to mark as read
    pub message_id: i64,
}

impl ReadBusinessMessageParams {
    /// Construct with the required parameters: `business_connection_id`, `chat_id`, `message_id`.
    #[must_use]
    pub fn new(
        business_connection_id: impl Into<String>,
        chat_id: impl Into<i64>,
        message_id: impl Into<i64>,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            chat_id: chat_id.into(),
            message_id: message_id.into(),
        }
    }
}

/// Parameters for Telegram [`refundStarPayment`](https://core.telegram.org/bots/api#refundstarpayment).
///
/// Refunds a successful payment in Telegram Stars . Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct RefundStarPaymentParams {
    /// Identifier of the user whose payment will be refunded
    pub user_id: i64,
    /// Telegram payment identifier
    pub telegram_payment_charge_id: String,
}

impl RefundStarPaymentParams {
    /// Construct with the required parameters: `user_id`, `telegram_payment_charge_id`.
    #[must_use]
    pub fn new(user_id: impl Into<i64>, telegram_payment_charge_id: impl Into<String>) -> Self {
        Self {
            user_id: user_id.into(),
            telegram_payment_charge_id: telegram_payment_charge_id.into(),
        }
    }
}

/// Parameters for Telegram [`removeBusinessAccountProfilePhoto`](https://core.telegram.org/bots/api#removebusinessaccountprofilephoto).
///
/// Removes the current profile photo of a managed business account. Requires the
/// can_edit_profile_photo business bot right. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct RemoveBusinessAccountProfilePhotoParams {
    /// Unique identifier of the business connection
    pub business_connection_id: String,
    /// Pass True to remove the public photo, which is visible even if the main photo is hidden by the
    /// business account's privacy settings. After the main photo is removed, the previous profile photo
    /// (if present) becomes the main photo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_public: Option<bool>,
}

impl RemoveBusinessAccountProfilePhotoParams {
    /// Construct with the required parameters: `business_connection_id`.
    #[must_use]
    pub fn new(business_connection_id: impl Into<String>) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            is_public: None,
        }
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn is_public(mut self, value: bool) -> Self {
        self.is_public = Some(value);
        self
    }
}

/// Parameters for Telegram [`removeChatVerification`](https://core.telegram.org/bots/api#removechatverification).
///
/// Removes verification from a chat that is currently verified on behalf of the organization
/// represented by the bot. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RemoveChatVerificationParams {
    /// Unique identifier for the target chat or username of the target bot or channel in the format
    /// @username
    pub chat_id: crate::chat_id::ChatId,
}

impl RemoveChatVerificationParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

/// Parameters for Telegram [`removeMyProfilePhoto`](https://core.telegram.org/bots/api#removemyprofilephoto).
///
/// Removes the profile photo of the bot. Requires no parameters. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct RemoveMyProfilePhotoParams {}

impl RemoveMyProfilePhotoParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {}
    }
}

/// Parameters for Telegram [`removeUserVerification`](https://core.telegram.org/bots/api#removeuserverification).
///
/// Removes verification from a user who is currently verified on behalf of the organization
/// represented by the bot. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct RemoveUserVerificationParams {
    /// Unique identifier of the target user
    pub user_id: i64,
}

impl RemoveUserVerificationParams {
    /// Construct with the required parameters: `user_id`.
    #[must_use]
    pub fn new(user_id: impl Into<i64>) -> Self {
        Self {
            user_id: user_id.into(),
        }
    }
}

/// Parameters for Telegram [`reopenForumTopic`](https://core.telegram.org/bots/api#reopenforumtopic).
///
/// Use this method to reopen a closed topic in a forum supergroup chat. The bot must be an
/// administrator in the chat for this to work and must have the can_manage_topics administrator
/// rights, unless it is the creator of the topic. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ReopenForumTopicParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread of the forum topic
    pub message_thread_id: i64,
}

impl ReopenForumTopicParams {
    /// Construct with the required parameters: `chat_id`, `message_thread_id`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        message_thread_id: impl Into<i64>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id: message_thread_id.into(),
        }
    }
}

/// Parameters for Telegram [`reopenGeneralForumTopic`](https://core.telegram.org/bots/api#reopengeneralforumtopic).
///
/// Use this method to reopen a closed 'General' topic in a forum supergroup chat. The bot must be an
/// administrator in the chat for this to work and must have the can_manage_topics administrator
/// rights. The topic will be automatically unhidden if it was hidden. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ReopenGeneralForumTopicParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
}

impl ReopenGeneralForumTopicParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

/// Parameters for Telegram [`replaceManagedBotToken`](https://core.telegram.org/bots/api#replacemanagedbottoken).
///
/// Use this method to revoke the current token of a managed bot and generate a new one. Returns the
/// new token as String on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct ReplaceManagedBotTokenParams {
    /// User identifier of the managed bot whose token will be replaced
    pub user_id: i64,
}

impl ReplaceManagedBotTokenParams {
    /// Construct with the required parameters: `user_id`.
    #[must_use]
    pub fn new(user_id: impl Into<i64>) -> Self {
        Self {
            user_id: user_id.into(),
        }
    }
}

/// Parameters for Telegram [`replaceStickerInSet`](https://core.telegram.org/bots/api#replacestickerinset).
///
/// Use this method to replace an existing sticker in a sticker set with a new one. The method is
/// equivalent to calling deleteStickerFromSet , then addStickerToSet , then setStickerPositionInSet .
/// Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct ReplaceStickerInSetParams {
    /// User identifier of the sticker set owner
    pub user_id: i64,
    /// Sticker set name
    pub name: String,
    /// File identifier of the replaced sticker
    pub old_sticker: String,
    /// A JSON-serialized object with information about the added sticker. If exactly the same sticker had
    /// already been added to the set, then the set remains unchanged.
    pub sticker: InputSticker,
}

impl ReplaceStickerInSetParams {
    /// Construct with the required parameters: `user_id`, `name`, `old_sticker`, `sticker`.
    #[must_use]
    pub fn new(
        user_id: impl Into<i64>,
        name: impl Into<String>,
        old_sticker: impl Into<String>,
        sticker: InputSticker,
    ) -> Self {
        Self {
            user_id: user_id.into(),
            name: name.into(),
            old_sticker: old_sticker.into(),
            sticker,
        }
    }
}

/// Parameters for Telegram [`repostStory`](https://core.telegram.org/bots/api#repoststory).
///
/// Reposts a story on behalf of a business account from another business account. Both business
/// accounts must be managed by the same bot, and the story on the source account must have been
/// posted (or reposted) by the bot. Requires the can_manage_stories business bot right for both
/// business accounts. Returns Story on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct RepostStoryParams {
    /// Unique identifier of the business connection
    pub business_connection_id: String,
    /// Unique identifier of the chat which posted the story that should be reposted
    pub from_chat_id: i64,
    /// Unique identifier of the story that should be reposted
    pub from_story_id: i64,
    /// Period after which the story is moved to the archive, in seconds; must be one of 6 * 3600 , 12 *
    /// 3600 , 86400 , or 2 * 86400
    pub active_period: i64,
    /// Pass True to keep the story accessible after it expires
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_to_chat_page: Option<bool>,
    /// Pass True if the content of the story must be protected from forwarding and screenshotting
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
}

impl RepostStoryParams {
    /// Construct with the required parameters: `business_connection_id`, `from_chat_id`, `from_story_id`, `active_period`.
    #[must_use]
    pub fn new(
        business_connection_id: impl Into<String>,
        from_chat_id: impl Into<i64>,
        from_story_id: impl Into<i64>,
        active_period: impl Into<i64>,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            from_chat_id: from_chat_id.into(),
            from_story_id: from_story_id.into(),
            active_period: active_period.into(),
            post_to_chat_page: None,
            protect_content: None,
        }
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn post_to_chat_page(mut self, value: bool) -> Self {
        self.post_to_chat_page = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }
}

/// Parameters for Telegram [`restrictChatMember`](https://core.telegram.org/bots/api#restrictchatmember).
///
/// Use this method to restrict a user in a supergroup. The bot must be an administrator in the
/// supergroup for this to work and must have the appropriate administrator rights. Pass True for all
/// permissions to lift restrictions from a user. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RestrictChatMemberParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier of the target user
    pub user_id: i64,
    /// A JSON-serialized object for new user permissions
    pub permissions: ChatPermissions,
    /// Pass True if chat permissions are set independently. Otherwise, the can_send_other_messages and
    /// can_add_web_page_previews permissions will imply the can_send_messages , can_send_audios ,
    /// can_send_documents , can_send_photos , can_send_videos , can_send_video_notes , and
    /// can_send_voice_notes permissions; the can_send_polls permission will imply the can_send_messages
    /// permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_independent_chat_permissions: Option<bool>,
    /// Date when restrictions will be lifted for the user; Unix time. If user is restricted for more than
    /// 366 days or less than 30 seconds from the current time, they are considered to be restricted
    /// forever.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until_date: Option<i64>,
}

impl RestrictChatMemberParams {
    /// Construct with the required parameters: `chat_id`, `user_id`, `permissions`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        user_id: impl Into<i64>,
        permissions: ChatPermissions,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id: user_id.into(),
            permissions,
            use_independent_chat_permissions: None,
            until_date: None,
        }
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn use_independent_chat_permissions(mut self, value: bool) -> Self {
        self.use_independent_chat_permissions = Some(value);
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn until_date(mut self, value: impl Into<i64>) -> Self {
        self.until_date = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`revokeChatInviteLink`](https://core.telegram.org/bots/api#revokechatinvitelink).
///
/// Use this method to revoke an invite link created by the bot. If the primary link is revoked, a new
/// link is automatically generated. The bot must be an administrator in the chat for this to work and
/// must have the appropriate administrator rights. Returns the revoked invite link as ChatInviteLink
/// object.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RevokeChatInviteLinkParams {
    /// Unique identifier of the target chat or username of the target channel in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// The invite link to revoke
    pub invite_link: String,
}

impl RevokeChatInviteLinkParams {
    /// Construct with the required parameters: `chat_id`, `invite_link`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, invite_link: impl Into<String>) -> Self {
        Self {
            chat_id: chat_id.into(),
            invite_link: invite_link.into(),
        }
    }
}

/// Parameters for Telegram [`savePreparedInlineMessage`](https://core.telegram.org/bots/api#savepreparedinlinemessage).
///
/// Stores a message that can be sent by a user of a Mini App. Returns a PreparedInlineMessage object.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SavePreparedInlineMessageParams {
    /// Unique identifier of the target user that can use the prepared message
    pub user_id: i64,
    /// A JSON-serialized object describing the message to be sent
    pub result: InlineQueryResult,
    /// Pass True if the message can be sent to private chats with users
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_user_chats: Option<bool>,
    /// Pass True if the message can be sent to private chats with bots
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_bot_chats: Option<bool>,
    /// Pass True if the message can be sent to group and supergroup chats
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_group_chats: Option<bool>,
    /// Pass True if the message can be sent to channel chats
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_channel_chats: Option<bool>,
}

impl SavePreparedInlineMessageParams {
    /// Construct with the required parameters: `user_id`, `result`.
    #[must_use]
    pub fn new(user_id: impl Into<i64>, result: InlineQueryResult) -> Self {
        Self {
            user_id: user_id.into(),
            result,
            allow_user_chats: None,
            allow_bot_chats: None,
            allow_group_chats: None,
            allow_channel_chats: None,
        }
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_user_chats(mut self, value: bool) -> Self {
        self.allow_user_chats = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_bot_chats(mut self, value: bool) -> Self {
        self.allow_bot_chats = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_group_chats(mut self, value: bool) -> Self {
        self.allow_group_chats = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_channel_chats(mut self, value: bool) -> Self {
        self.allow_channel_chats = Some(value);
        self
    }
}

/// Parameters for Telegram [`savePreparedKeyboardButton`](https://core.telegram.org/bots/api#savepreparedkeyboardbutton).
///
/// Stores a keyboard button that can be used by a user within a Mini App. Returns a
/// PreparedKeyboardButton object.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SavePreparedKeyboardButtonParams {
    /// Unique identifier of the target user that can use the button
    pub user_id: i64,
    /// A JSON-serialized object describing the button to be saved. The button must be of the type
    /// request_users , request_chat , or request_managed_bot .
    pub button: KeyboardButton,
}

impl SavePreparedKeyboardButtonParams {
    /// Construct with the required parameters: `user_id`, `button`.
    #[must_use]
    pub fn new(user_id: impl Into<i64>, button: KeyboardButton) -> Self {
        Self {
            user_id: user_id.into(),
            button,
        }
    }
}

/// Parameters for Telegram [`sendAnimation`](https://core.telegram.org/bots/api#sendanimation).
///
/// Use this method to send animation files (GIF or H.264/MPEG-4 AVC video without sound). On success,
/// the sent Message is returned. Bots can currently send animation files of up to 50 MB in size, this
/// limit may be changed in the future.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendAnimationParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    /// Animation to send. Pass a file_id as String to send an animation that exists on the Telegram
    /// servers (recommended), pass an HTTP URL as a String for Telegram to get an animation from the
    /// Internet, or upload a new animation using multipart/form-data. More information on Sending Files »
    pub animation: crate::input_file::InputFile,
    /// Duration of sent animation in seconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// Animation width
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// Animation height
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported
    /// server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A thumbnail's
    /// width and height should not exceed 320. Ignored if the file is not uploaded using
    /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
    /// pass “attach://<file_attach_name>” if the thumbnail was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files »
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::input_file::InputFile>,
    /// Animation caption (may also be used when resending animation by file_id ), 0-1024 characters after
    /// entities parsing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Mode for parsing entities in the animation caption. See formatting options for more details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Pass True if the caption must be shown above the message media
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Pass True if the animation needs to be covered with a spoiler animation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; for private chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_post_parameters: Option<SuggestedPostParameters>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// Additional interface options. A JSON-serialized object for an inline keyboard , custom reply
    /// keyboard , instructions to remove a reply keyboard or to force a reply from the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<ReplyMarkup>,
}

impl SendAnimationParams {
    /// Construct with the required parameters: `chat_id`, `animation`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        animation: impl Into<crate::input_file::InputFile>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            animation: animation.into(),
            duration: None,
            width: None,
            height: None,
            thumbnail: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            has_spoiler: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `EphemeralMessageParameters`.
    #[must_use]
    pub fn ephemeral_message_parameters(mut self, value: EphemeralMessageParameters) -> Self {
        self.ephemeral_message_parameters = Some(value);
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn duration(mut self, value: impl Into<i64>) -> Self {
        self.duration = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn width(mut self, value: impl Into<i64>) -> Self {
        self.width = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn height(mut self, value: impl Into<i64>) -> Self {
        self.height = Some(value.into());
        self
    }

    /// Sets `InputFile or String`.
    #[must_use]
    pub fn thumbnail(mut self, value: impl Into<crate::input_file::InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<String>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn caption_entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.caption_entities = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn has_spoiler(mut self, value: bool) -> Self {
        self.has_spoiler = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `SuggestedPostParameters`.
    #[must_use]
    pub fn suggested_post_parameters(mut self, value: SuggestedPostParameters) -> Self {
        self.suggested_post_parameters = Some(value);
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup or ReplyKeyboardMarkup or ReplyKeyboardRemove or ForceReply`.
    #[must_use]
    pub fn reply_markup(mut self, value: ReplyMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendAudio`](https://core.telegram.org/bots/api#sendaudio).
///
/// Use this method to send audio files, if you want Telegram clients to display them in the music
/// player. Your audio must be in the .MP3 or .M4A format. On success, the sent Message is returned.
/// Bots can currently send audio files of up to 50 MB in size, this limit may be changed in the
/// future.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendAudioParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    /// Audio file to send. Pass a file_id as String to send an audio file that exists on the Telegram
    /// servers (recommended), pass an HTTP URL as a String for Telegram to get an audio file from the
    /// Internet, or upload a new one using multipart/form-data. More information on Sending Files »
    pub audio: crate::input_file::InputFile,
    /// Audio caption, 0-1024 characters after entities parsing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Mode for parsing entities in the audio caption. See formatting options for more details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Duration of the audio in seconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// Performer
    #[serde(skip_serializing_if = "Option::is_none")]
    pub performer: Option<String>,
    /// Track name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported
    /// server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A thumbnail's
    /// width and height should not exceed 320. Ignored if the file is not uploaded using
    /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
    /// pass “attach://<file_attach_name>” if the thumbnail was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files »
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::input_file::InputFile>,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; for private chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_post_parameters: Option<SuggestedPostParameters>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// Additional interface options. A JSON-serialized object for an inline keyboard , custom reply
    /// keyboard , instructions to remove a reply keyboard or to force a reply from the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<ReplyMarkup>,
}

impl SendAudioParams {
    /// Construct with the required parameters: `chat_id`, `audio`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        audio: impl Into<crate::input_file::InputFile>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            audio: audio.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            duration: None,
            performer: None,
            title: None,
            thumbnail: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `EphemeralMessageParameters`.
    #[must_use]
    pub fn ephemeral_message_parameters(mut self, value: EphemeralMessageParameters) -> Self {
        self.ephemeral_message_parameters = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<String>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn caption_entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.caption_entities = Some(value);
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn duration(mut self, value: impl Into<i64>) -> Self {
        self.duration = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn performer(mut self, value: impl Into<String>) -> Self {
        self.performer = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Sets `InputFile or String`.
    #[must_use]
    pub fn thumbnail(mut self, value: impl Into<crate::input_file::InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `SuggestedPostParameters`.
    #[must_use]
    pub fn suggested_post_parameters(mut self, value: SuggestedPostParameters) -> Self {
        self.suggested_post_parameters = Some(value);
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup or ReplyKeyboardMarkup or ReplyKeyboardRemove or ForceReply`.
    #[must_use]
    pub fn reply_markup(mut self, value: ReplyMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendChatAction`](https://core.telegram.org/bots/api#sendchataction).
///
/// Use this method when you need to tell the user that something is happening on the bot's side. The
/// status is set for 5 seconds or less (when a message arrives from your bot, Telegram clients clear
/// its typing status). Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendChatActionParams {
    /// Unique identifier of the business connection on behalf of which the action will be sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target bot or supergroup in the format
    /// @username . Channel chats and channel direct messages chats aren't supported.
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread or topic of a forum; for supergroups and private
    /// chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Type of action to broadcast. Choose one, depending on what the user is about to receive: typing
    /// for text messages , upload_photo for photos , record_video or upload_video for videos ,
    /// record_voice or upload_voice for voice notes , upload_document for general files , choose_sticker
    /// for stickers , find_location for location data , record_video_note or upload_video_note for video
    /// notes .
    pub action: String,
}

impl SendChatActionParams {
    /// Construct with the required parameters: `chat_id`, `action`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, action: impl Into<String>) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            action: action.into(),
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`sendChatJoinRequestWebApp`](https://core.telegram.org/bots/api#sendchatjoinrequestwebapp).
///
/// Use this method to process a received chat join request query by showing a Mini App to the user
/// before deciding the outcome. Call answerChatJoinRequestQuery to resolve the join request query
/// based on the user interaction with the Mini App. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SendChatJoinRequestWebAppParams {
    /// Unique identifier of the join request query
    pub chat_join_request_query_id: String,
    /// An HTTPS URL of a Web App to be opened with additional data as specified in Initializing Web Apps
    pub web_app_url: String,
}

impl SendChatJoinRequestWebAppParams {
    /// Construct with the required parameters: `chat_join_request_query_id`, `web_app_url`.
    #[must_use]
    pub fn new(
        chat_join_request_query_id: impl Into<String>,
        web_app_url: impl Into<String>,
    ) -> Self {
        Self {
            chat_join_request_query_id: chat_join_request_query_id.into(),
            web_app_url: web_app_url.into(),
        }
    }
}

/// Parameters for Telegram [`sendChecklist`](https://core.telegram.org/bots/api#sendchecklist).
///
/// Use this method to send a checklist on behalf of a connected business account. On success, the
/// sent Message is returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendChecklistParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    pub business_connection_id: String,
    /// Unique identifier for the target chat or username of the target bot in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// A JSON-serialized object for the checklist to send
    pub checklist: InputChecklist,
    /// Sends the message silently. Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Unique identifier of the message effect to be added to the message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// A JSON-serialized object for description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// A JSON-serialized object for an inline keyboard
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
}

impl SendChecklistParams {
    /// Construct with the required parameters: `business_connection_id`, `chat_id`, `checklist`.
    #[must_use]
    pub fn new(
        business_connection_id: impl Into<String>,
        chat_id: impl Into<crate::chat_id::ChatId>,
        checklist: InputChecklist,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            chat_id: chat_id.into(),
            checklist,
            disable_notification: None,
            protect_content: None,
            message_effect_id: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup`.
    #[must_use]
    pub fn reply_markup(mut self, value: InlineKeyboardMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendContact`](https://core.telegram.org/bots/api#sendcontact).
///
/// Use this method to send phone contacts. On success, the sent Message is returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendContactParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    /// Contact's phone number
    pub phone_number: String,
    /// Contact's first name
    pub first_name: String,
    /// Contact's last name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Additional data about the contact in the form of a vCard , 0-2048 bytes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vcard: Option<String>,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; for private chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_post_parameters: Option<SuggestedPostParameters>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// Additional interface options. A JSON-serialized object for an inline keyboard , custom reply
    /// keyboard , instructions to remove a reply keyboard or to force a reply from the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<ReplyMarkup>,
}

impl SendContactParams {
    /// Construct with the required parameters: `chat_id`, `phone_number`, `first_name`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        phone_number: impl Into<String>,
        first_name: impl Into<String>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            phone_number: phone_number.into(),
            first_name: first_name.into(),
            last_name: None,
            vcard: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `EphemeralMessageParameters`.
    #[must_use]
    pub fn ephemeral_message_parameters(mut self, value: EphemeralMessageParameters) -> Self {
        self.ephemeral_message_parameters = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn vcard(mut self, value: impl Into<String>) -> Self {
        self.vcard = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `SuggestedPostParameters`.
    #[must_use]
    pub fn suggested_post_parameters(mut self, value: SuggestedPostParameters) -> Self {
        self.suggested_post_parameters = Some(value);
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup or ReplyKeyboardMarkup or ReplyKeyboardRemove or ForceReply`.
    #[must_use]
    pub fn reply_markup(mut self, value: ReplyMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendDice`](https://core.telegram.org/bots/api#senddice).
///
/// Use this method to send an animated emoji that will display a random value. On success, the sent
/// Message is returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendDiceParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// Emoji on which the dice throw animation is based. Currently, must be one of “ ”, “ ”, “ ”, “ ”, “
    /// ”, or “ ”. Dice can have values 1-6 for “ ”, “ ” and “ ”, values 1-5 for “ ” and “ ”, and values
    /// 1-64 for “ ”. Defaults to “ ”.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<String>,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; for private chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_post_parameters: Option<SuggestedPostParameters>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// Additional interface options. A JSON-serialized object for an inline keyboard , custom reply
    /// keyboard , instructions to remove a reply keyboard or to force a reply from the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<ReplyMarkup>,
}

impl SendDiceParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            emoji: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn emoji(mut self, value: impl Into<String>) -> Self {
        self.emoji = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `SuggestedPostParameters`.
    #[must_use]
    pub fn suggested_post_parameters(mut self, value: SuggestedPostParameters) -> Self {
        self.suggested_post_parameters = Some(value);
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup or ReplyKeyboardMarkup or ReplyKeyboardRemove or ForceReply`.
    #[must_use]
    pub fn reply_markup(mut self, value: ReplyMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendDocument`](https://core.telegram.org/bots/api#senddocument).
///
/// Use this method to send general files. On success, the sent Message is returned. Bots can
/// currently send files of any type of up to 50 MB in size, this limit may be changed in the future.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendDocumentParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    /// File to send. Pass a file_id as String to send a file that exists on the Telegram servers
    /// (recommended), pass an HTTP URL as a String for Telegram to get a file from the Internet, or
    /// upload a new one using multipart/form-data. More information on Sending Files »
    pub document: crate::input_file::InputFile,
    /// Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported
    /// server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A thumbnail's
    /// width and height should not exceed 320. Ignored if the file is not uploaded using
    /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
    /// pass “attach://<file_attach_name>” if the thumbnail was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files »
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::input_file::InputFile>,
    /// Document caption (may also be used when resending documents by file_id ), 0-1024 characters after
    /// entities parsing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Mode for parsing entities in the document caption. See formatting options for more details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Disables automatic server-side content type detection for files uploaded using multipart/form-data
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_content_type_detection: Option<bool>,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; for private chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_post_parameters: Option<SuggestedPostParameters>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// Additional interface options. A JSON-serialized object for an inline keyboard , custom reply
    /// keyboard , instructions to remove a reply keyboard or to force a reply from the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<ReplyMarkup>,
}

impl SendDocumentParams {
    /// Construct with the required parameters: `chat_id`, `document`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        document: impl Into<crate::input_file::InputFile>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            document: document.into(),
            thumbnail: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            disable_content_type_detection: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `EphemeralMessageParameters`.
    #[must_use]
    pub fn ephemeral_message_parameters(mut self, value: EphemeralMessageParameters) -> Self {
        self.ephemeral_message_parameters = Some(value);
        self
    }

    /// Sets `InputFile or String`.
    #[must_use]
    pub fn thumbnail(mut self, value: impl Into<crate::input_file::InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<String>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn caption_entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.caption_entities = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_content_type_detection(mut self, value: bool) -> Self {
        self.disable_content_type_detection = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `SuggestedPostParameters`.
    #[must_use]
    pub fn suggested_post_parameters(mut self, value: SuggestedPostParameters) -> Self {
        self.suggested_post_parameters = Some(value);
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup or ReplyKeyboardMarkup or ReplyKeyboardRemove or ForceReply`.
    #[must_use]
    pub fn reply_markup(mut self, value: ReplyMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendGame`](https://core.telegram.org/bots/api#sendgame).
///
/// Use this method to send a game. On success, the sent Message is returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendGameParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target bot in the format @username .
    /// Games can't be sent to channel direct messages chats and channel chats.
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Short name of the game, serves as the unique identifier for the game. Set up your games via
    /// @BotFather .
    pub game_short_name: String,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; for private chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// A JSON-serialized object for an inline keyboard . If empty, one 'Play game_title' button will be
    /// shown. If not empty, the first button must launch the game.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
}

impl SendGameParams {
    /// Construct with the required parameters: `chat_id`, `game_short_name`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        game_short_name: impl Into<String>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            game_short_name: game_short_name.into(),
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup`.
    #[must_use]
    pub fn reply_markup(mut self, value: InlineKeyboardMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendGift`](https://core.telegram.org/bots/api#sendgift).
///
/// Sends a gift to the given user or channel chat. The gift can't be converted to Telegram Stars by
/// the receiver. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SendGiftParams {
    /// Required if chat_id is not specified. Unique identifier of the target user who will receive the
    /// gift.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<i64>,
    /// Required if user_id is not specified. Unique identifier for the chat or username of the channel
    /// (in the format @username ) that will receive the gift.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_id: Option<crate::chat_id::ChatId>,
    /// Identifier of the gift; limited gifts can't be sent to channel chats
    pub gift_id: String,
    /// Pass True to pay for the gift upgrade from the bot's balance, thereby making the upgrade free for
    /// the receiver
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pay_for_upgrade: Option<bool>,
    /// Text that will be shown along with the gift; 0-128 characters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Mode for parsing entities in the text. See formatting options for more details. Entities other
    /// than “bold”, “italic”, “underline”, “strikethrough”, “spoiler”, “custom_emoji”, and “date_time”
    /// are ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in the gift text. It can be specified
    /// instead of text_parse_mode . Entities other than “bold”, “italic”, “underline”, “strikethrough”,
    /// “spoiler”, “custom_emoji”, and “date_time” are ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_entities: Option<Vec<MessageEntity>>,
}

impl SendGiftParams {
    /// Construct with the required parameters: `gift_id`.
    #[must_use]
    pub fn new(gift_id: impl Into<String>) -> Self {
        Self {
            user_id: None,
            chat_id: None,
            gift_id: gift_id.into(),
            pay_for_upgrade: None,
            text: None,
            text_parse_mode: None,
            text_entities: None,
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn user_id(mut self, value: impl Into<i64>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    /// Sets `Integer or String`.
    #[must_use]
    pub fn chat_id(mut self, value: impl Into<crate::chat_id::ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn pay_for_upgrade(mut self, value: bool) -> Self {
        self.pay_for_upgrade = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn text_parse_mode(mut self, value: impl Into<String>) -> Self {
        self.text_parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn text_entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.text_entities = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendInvoice`](https://core.telegram.org/bots/api#sendinvoice).
///
/// Use this method to send invoices. On success, the sent Message is returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendInvoiceParams {
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// Product name, 1-32 characters
    pub title: String,
    /// Product description, 1-255 characters
    pub description: String,
    /// Bot-defined invoice payload, 1-128 bytes. This will not be displayed to the user, use it for your
    /// internal processes.
    pub payload: String,
    /// Payment provider token, obtained via @BotFather . Pass an empty string for payments in Telegram
    /// Stars .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_token: Option<String>,
    /// Three-letter ISO 4217 currency code, see more on currencies . Pass “XTR” for payments in Telegram
    /// Stars .
    pub currency: String,
    /// Price breakdown, a JSON-serialized list of components (e.g. product price, tax, discount, delivery
    /// cost, delivery tax, bonus, etc.). Must contain exactly one item for payments in Telegram Stars .
    pub prices: Vec<LabeledPrice>,
    /// The maximum accepted amount for tips in the smallest units of the currency (integer, not
    /// float/double). For example, for a maximum tip of US$ 1.45 pass max_tip_amount = 145 . See the exp
    /// parameter in currencies.json , it shows the number of digits past the decimal point for each
    /// currency (2 for the majority of currencies). Defaults to 0. Not supported for payments in Telegram
    /// Stars .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tip_amount: Option<i64>,
    /// A JSON-serialized Array of suggested amounts of tips in the smallest units of the currency
    /// (integer, not float/double). At most 4 suggested tip amounts can be specified. The suggested tip
    /// amounts must be positive, passed in a strictly increased order and must not exceed max_tip_amount
    /// .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_tip_amounts: Option<Vec<i64>>,
    /// Unique deep-linking parameter. If left empty, forwarded copies of the sent message will have a Pay
    /// button, allowing multiple users to pay directly from the forwarded message, using the same
    /// invoice. If non-empty, forwarded copies of the sent message will have a URL button with a deep
    /// link to the bot (instead of a Pay button), with the value used as the start parameter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_parameter: Option<String>,
    /// JSON-serialized data about the invoice, which will be shared with the payment provider. A detailed
    /// description of required fields should be provided by the payment provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_data: Option<String>,
    /// URL of the product photo for the invoice. Can be a photo of the goods or a marketing image for a
    /// service. People like it better when they see what they are paying for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_url: Option<String>,
    /// Photo size in bytes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_size: Option<i64>,
    /// Photo width
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_width: Option<i64>,
    /// Photo height
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_height: Option<i64>,
    /// Pass True if you require the user's full name to complete the order. Ignored for payments in
    /// Telegram Stars .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub need_name: Option<bool>,
    /// Pass True if you require the user's phone number to complete the order. Ignored for payments in
    /// Telegram Stars .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub need_phone_number: Option<bool>,
    /// Pass True if you require the user's email address to complete the order. Ignored for payments in
    /// Telegram Stars .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub need_email: Option<bool>,
    /// Pass True if you require the user's shipping address to complete the order. Ignored for payments
    /// in Telegram Stars .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub need_shipping_address: Option<bool>,
    /// Pass True if the user's phone number should be sent to the provider. Ignored for payments in
    /// Telegram Stars .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_phone_number_to_provider: Option<bool>,
    /// Pass True if the user's email address should be sent to the provider. Ignored for payments in
    /// Telegram Stars .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_email_to_provider: Option<bool>,
    /// Pass True if the final price depends on the shipping method. Ignored for payments in Telegram
    /// Stars .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_flexible: Option<bool>,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; for private chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_post_parameters: Option<SuggestedPostParameters>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// A JSON-serialized object for an inline keyboard . If empty, one 'Pay total price ' button will be
    /// shown. If not empty, the first button must be a Pay button.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
}

impl SendInvoiceParams {
    /// Construct with the required parameters: `chat_id`, `title`, `description`, `payload`, `currency`, `prices`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        title: impl Into<String>,
        description: impl Into<String>,
        payload: impl Into<String>,
        currency: impl Into<String>,
        prices: Vec<LabeledPrice>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            title: title.into(),
            description: description.into(),
            payload: payload.into(),
            provider_token: None,
            currency: currency.into(),
            prices,
            max_tip_amount: None,
            suggested_tip_amounts: None,
            start_parameter: None,
            provider_data: None,
            photo_url: None,
            photo_size: None,
            photo_width: None,
            photo_height: None,
            need_name: None,
            need_phone_number: None,
            need_email: None,
            need_shipping_address: None,
            send_phone_number_to_provider: None,
            send_email_to_provider: None,
            is_flexible: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn provider_token(mut self, value: impl Into<String>) -> Self {
        self.provider_token = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn max_tip_amount(mut self, value: impl Into<i64>) -> Self {
        self.max_tip_amount = Some(value.into());
        self
    }

    /// Sets `Array of Integer`.
    #[must_use]
    pub fn suggested_tip_amounts(mut self, value: Vec<i64>) -> Self {
        self.suggested_tip_amounts = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn start_parameter(mut self, value: impl Into<String>) -> Self {
        self.start_parameter = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn provider_data(mut self, value: impl Into<String>) -> Self {
        self.provider_data = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn photo_url(mut self, value: impl Into<String>) -> Self {
        self.photo_url = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn photo_size(mut self, value: impl Into<i64>) -> Self {
        self.photo_size = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn photo_width(mut self, value: impl Into<i64>) -> Self {
        self.photo_width = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn photo_height(mut self, value: impl Into<i64>) -> Self {
        self.photo_height = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn need_name(mut self, value: bool) -> Self {
        self.need_name = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn need_phone_number(mut self, value: bool) -> Self {
        self.need_phone_number = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn need_email(mut self, value: bool) -> Self {
        self.need_email = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn need_shipping_address(mut self, value: bool) -> Self {
        self.need_shipping_address = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn send_phone_number_to_provider(mut self, value: bool) -> Self {
        self.send_phone_number_to_provider = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn send_email_to_provider(mut self, value: bool) -> Self {
        self.send_email_to_provider = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn is_flexible(mut self, value: bool) -> Self {
        self.is_flexible = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `SuggestedPostParameters`.
    #[must_use]
    pub fn suggested_post_parameters(mut self, value: SuggestedPostParameters) -> Self {
        self.suggested_post_parameters = Some(value);
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup`.
    #[must_use]
    pub fn reply_markup(mut self, value: InlineKeyboardMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendLivePhoto`](https://core.telegram.org/bots/api#sendlivephoto).
///
/// Use this method to send live photos. On success, the sent Message is returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendLivePhotoParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target channel (in the format
    /// @channelusername )
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    /// Live photo video to send. The video must be no longer than 10 seconds and must not exceed 10 MB in
    /// size. Pass a file_id as String to send a video that exists on the Telegram servers (recommended)
    /// or upload a new video using multipart/form-data. More information on Sending Files » . Sending
    /// live photos by a URL is currently unsupported.
    pub live_photo: crate::input_file::InputFile,
    /// The static photo to send. Pass a file_id as String to send a photo that exists on the Telegram
    /// servers (recommended) or upload a new video using multipart/form-data. More information on Sending
    /// Files » . Sending live photos by a URL is currently unsupported.
    pub photo: crate::input_file::InputFile,
    /// Video caption (may also be used when resending videos by file_id ), 0-1024 characters after
    /// entities parsing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Mode for parsing entities in the video caption. See formatting options for more details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Pass True if the caption must be shown above the message media
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Pass True if the video needs to be covered with a spoiler animation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; for private chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_post_parameters: Option<SuggestedPostParameters>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// Additional interface options. A JSON-serialized object for an inline keyboard , custom reply
    /// keyboard , instructions to remove a reply keyboard or to force a reply from the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<ReplyMarkup>,
}

impl SendLivePhotoParams {
    /// Construct with the required parameters: `chat_id`, `live_photo`, `photo`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        live_photo: impl Into<crate::input_file::InputFile>,
        photo: impl Into<crate::input_file::InputFile>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            live_photo: live_photo.into(),
            photo: photo.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            has_spoiler: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `EphemeralMessageParameters`.
    #[must_use]
    pub fn ephemeral_message_parameters(mut self, value: EphemeralMessageParameters) -> Self {
        self.ephemeral_message_parameters = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<String>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn caption_entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.caption_entities = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn has_spoiler(mut self, value: bool) -> Self {
        self.has_spoiler = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `SuggestedPostParameters`.
    #[must_use]
    pub fn suggested_post_parameters(mut self, value: SuggestedPostParameters) -> Self {
        self.suggested_post_parameters = Some(value);
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup or ReplyKeyboardMarkup or ReplyKeyboardRemove or ForceReply`.
    #[must_use]
    pub fn reply_markup(mut self, value: ReplyMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendLocation`](https://core.telegram.org/bots/api#sendlocation).
///
/// Use this method to send point on the map. On success, the sent Message is returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendLocationParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    /// Latitude of the location
    pub latitude: f64,
    /// Longitude of the location
    pub longitude: f64,
    /// The radius of uncertainty for the location, measured in meters; 0-1500
    #[serde(skip_serializing_if = "Option::is_none")]
    pub horizontal_accuracy: Option<f64>,
    /// Period in seconds during which the location will be updated (see Live Locations ), must be between
    /// 60 and 86400, or 0x7FFFFFFF for live locations that can be edited indefinitely. Must be 0 for
    /// ephemeral messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live_period: Option<i64>,
    /// For live locations, a direction in which the user is moving, in degrees. Must be between 1 and 360
    /// if specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heading: Option<i64>,
    /// For live locations, a maximum distance for proximity alerts about approaching another chat member,
    /// in meters. Must be between 1 and 100000 if specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proximity_alert_radius: Option<i64>,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; for private chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_post_parameters: Option<SuggestedPostParameters>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// Additional interface options. A JSON-serialized object for an inline keyboard , custom reply
    /// keyboard , instructions to remove a reply keyboard or to force a reply from the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<ReplyMarkup>,
}

impl SendLocationParams {
    /// Construct with the required parameters: `chat_id`, `latitude`, `longitude`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        latitude: impl Into<f64>,
        longitude: impl Into<f64>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            latitude: latitude.into(),
            longitude: longitude.into(),
            horizontal_accuracy: None,
            live_period: None,
            heading: None,
            proximity_alert_radius: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `EphemeralMessageParameters`.
    #[must_use]
    pub fn ephemeral_message_parameters(mut self, value: EphemeralMessageParameters) -> Self {
        self.ephemeral_message_parameters = Some(value);
        self
    }

    /// Sets `Float`.
    #[must_use]
    pub fn horizontal_accuracy(mut self, value: impl Into<f64>) -> Self {
        self.horizontal_accuracy = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn live_period(mut self, value: impl Into<i64>) -> Self {
        self.live_period = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn heading(mut self, value: impl Into<i64>) -> Self {
        self.heading = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn proximity_alert_radius(mut self, value: impl Into<i64>) -> Self {
        self.proximity_alert_radius = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `SuggestedPostParameters`.
    #[must_use]
    pub fn suggested_post_parameters(mut self, value: SuggestedPostParameters) -> Self {
        self.suggested_post_parameters = Some(value);
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup or ReplyKeyboardMarkup or ReplyKeyboardRemove or ForceReply`.
    #[must_use]
    pub fn reply_markup(mut self, value: ReplyMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendMediaGroup`](https://core.telegram.org/bots/api#sendmediagroup).
///
/// Use this method to send a group of photos, live photos, videos, documents or audios as an album.
/// Documents and audio files can be only grouped in an album with messages of the same type. On
/// success, an Array of Message objects that were sent is returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendMediaGroupParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the messages will be sent; required if the
    /// messages are sent to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// A JSON-serialized Array describing messages to be sent, must include 2-10 items
    pub media: Vec<InputMediaAudioUnion>,
    /// Sends messages silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent messages from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; for private chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
}

impl SendMediaGroupParams {
    /// Construct with the required parameters: `chat_id`, `media`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        media: Vec<InputMediaAudioUnion>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            media,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            reply_parameters: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendMessage`](https://core.telegram.org/bots/api#sendmessage).
///
/// Use this method to send text messages. On success, the sent Message is returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendMessageParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    /// Text of the message to be sent, 1-4096 characters after entities parsing
    pub text: String,
    /// Mode for parsing entities in the message text. See formatting options for more details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in message text, which can be specified
    /// instead of parse_mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<MessageEntity>>,
    /// Link preview generation options for the message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_preview_options: Option<LinkPreviewOptions>,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; for private chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_post_parameters: Option<SuggestedPostParameters>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// Additional interface options. A JSON-serialized object for an inline keyboard , custom reply
    /// keyboard , instructions to remove a reply keyboard or to force a reply from the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<ReplyMarkup>,
}

impl SendMessageParams {
    /// Construct with the required parameters: `chat_id`, `text`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, text: impl Into<String>) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            text: text.into(),
            parse_mode: None,
            entities: None,
            link_preview_options: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `EphemeralMessageParameters`.
    #[must_use]
    pub fn ephemeral_message_parameters(mut self, value: EphemeralMessageParameters) -> Self {
        self.ephemeral_message_parameters = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<String>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.entities = Some(value);
        self
    }

    /// Sets `LinkPreviewOptions`.
    #[must_use]
    pub fn link_preview_options(mut self, value: LinkPreviewOptions) -> Self {
        self.link_preview_options = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `SuggestedPostParameters`.
    #[must_use]
    pub fn suggested_post_parameters(mut self, value: SuggestedPostParameters) -> Self {
        self.suggested_post_parameters = Some(value);
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup or ReplyKeyboardMarkup or ReplyKeyboardRemove or ForceReply`.
    #[must_use]
    pub fn reply_markup(mut self, value: ReplyMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendMessageDraft`](https://core.telegram.org/bots/api#sendmessagedraft).
///
/// Use this method to stream a partial message to a user while the message is being generated. Note
/// that the streamed draft is ephemeral and acts as a temporary 30-second preview - once the output
/// is finalized, you must call sendMessage with the complete message to persist it in the user's
/// chat. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SendMessageDraftParams {
    /// Unique identifier for the target private chat
    pub chat_id: i64,
    /// Unique identifier for the target message thread
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Unique identifier of the message draft; must be non-zero. Changes to drafts with the same
    /// identifier are animated. Otherwise, the draft is replaced without animation.
    pub draft_id: i64,
    /// Text of the message to be sent, 0-4096 characters after entities parsing. Pass an empty text to
    /// show a “Thinking…” placeholder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Mode for parsing entities in the message text. See formatting options for more details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in message text, which can be specified
    /// instead of parse_mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<MessageEntity>>,
    /// Pass True to show the user a button to stop further drafts. The bot will receive an Update
    /// “stopped_message_generation” if the user presses the button.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_stop: Option<bool>,
    /// Pass True to keep the draft in the chat when the button is pressed. The draft will still disappear
    /// after a short time or if the bot sends a message. To fully preserve the partial draft, the bot
    /// should send it as a new message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_on_stop: Option<bool>,
}

impl SendMessageDraftParams {
    /// Construct with the required parameters: `chat_id`, `draft_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<i64>, draft_id: impl Into<i64>) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id: None,
            draft_id: draft_id.into(),
            text: None,
            parse_mode: None,
            entities: None,
            can_stop: None,
            keep_on_stop: None,
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<String>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.entities = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn can_stop(mut self, value: bool) -> Self {
        self.can_stop = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn keep_on_stop(mut self, value: bool) -> Self {
        self.keep_on_stop = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendPaidMedia`](https://core.telegram.org/bots/api#sendpaidmedia).
///
/// Use this method to send paid media. On success, the sent Message is returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendPaidMediaParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username . If the chat is a channel, all Telegram Star proceeds from this media will be
    /// credited to the chat's balance. Otherwise, they will be credited to the bot's balance.
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// The number of Telegram Stars that must be paid to buy access to the media; 1-25000
    pub star_count: i64,
    /// A JSON-serialized Array describing the media to be sent; up to 10 items
    pub media: Vec<InputPaidMedia>,
    /// Bot-defined paid media payload, 0-128 bytes. This will not be displayed to the user, use it for
    /// your internal processes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<String>,
    /// Media caption, 0-1024 characters after entities parsing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Mode for parsing entities in the media caption. See formatting options for more details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Pass True if the caption must be shown above the message media
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_post_parameters: Option<SuggestedPostParameters>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// Additional interface options. A JSON-serialized object for an inline keyboard , custom reply
    /// keyboard , instructions to remove a reply keyboard or to force a reply from the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<ReplyMarkup>,
}

impl SendPaidMediaParams {
    /// Construct with the required parameters: `chat_id`, `star_count`, `media`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        star_count: impl Into<i64>,
        media: Vec<InputPaidMedia>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            star_count: star_count.into(),
            media,
            payload: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn payload(mut self, value: impl Into<String>) -> Self {
        self.payload = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<String>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn caption_entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.caption_entities = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `SuggestedPostParameters`.
    #[must_use]
    pub fn suggested_post_parameters(mut self, value: SuggestedPostParameters) -> Self {
        self.suggested_post_parameters = Some(value);
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup or ReplyKeyboardMarkup or ReplyKeyboardRemove or ForceReply`.
    #[must_use]
    pub fn reply_markup(mut self, value: ReplyMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendPhoto`](https://core.telegram.org/bots/api#sendphoto).
///
/// Use this method to send photos. On success, the sent Message is returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendPhotoParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    /// Photo to send. Pass a file_id as String to send a photo that exists on the Telegram servers
    /// (recommended), pass an HTTP URL as a String for Telegram to get a photo from the Internet, or
    /// upload a new photo using multipart/form-data. The photo must be at most 10 MB in size. The photo's
    /// width and height must not exceed 10000 in total. Width and height ratio must be at most 20. More
    /// information on Sending Files »
    pub photo: crate::input_file::InputFile,
    /// Photo caption (may also be used when resending photos by file_id ), 0-1024 characters after
    /// entities parsing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Mode for parsing entities in the photo caption. See formatting options for more details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Pass True if the caption must be shown above the message media
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Pass True if the photo needs to be covered with a spoiler animation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; for private chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_post_parameters: Option<SuggestedPostParameters>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// Additional interface options. A JSON-serialized object for an inline keyboard , custom reply
    /// keyboard , instructions to remove a reply keyboard or to force a reply from the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<ReplyMarkup>,
}

impl SendPhotoParams {
    /// Construct with the required parameters: `chat_id`, `photo`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        photo: impl Into<crate::input_file::InputFile>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            photo: photo.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            has_spoiler: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `EphemeralMessageParameters`.
    #[must_use]
    pub fn ephemeral_message_parameters(mut self, value: EphemeralMessageParameters) -> Self {
        self.ephemeral_message_parameters = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<String>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn caption_entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.caption_entities = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn has_spoiler(mut self, value: bool) -> Self {
        self.has_spoiler = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `SuggestedPostParameters`.
    #[must_use]
    pub fn suggested_post_parameters(mut self, value: SuggestedPostParameters) -> Self {
        self.suggested_post_parameters = Some(value);
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup or ReplyKeyboardMarkup or ReplyKeyboardRemove or ForceReply`.
    #[must_use]
    pub fn reply_markup(mut self, value: ReplyMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendPoll`](https://core.telegram.org/bots/api#sendpoll).
///
/// Use this method to send a native poll. On success, the sent Message is returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendPollParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username . Polls can't be sent to channel direct messages chats.
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Poll question, 1-300 characters
    pub question: String,
    /// Mode for parsing entities in the question. See formatting options for more details. Currently,
    /// only custom emoji entities are allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question_parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in the poll question. It can be specified
    /// instead of question_parse_mode .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question_entities: Option<Vec<MessageEntity>>,
    /// A JSON-serialized list of 1-12 answer options
    pub options: Vec<InputPollOption>,
    /// True , if the poll needs to be anonymous, defaults to True
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_anonymous: Option<bool>,
    /// Poll type, “quiz” or “regular”, defaults to “regular”
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Pass True if the poll allows multiple answers, defaults to False
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allows_multiple_answers: Option<bool>,
    /// Pass True if the poll allows to change chosen answer options, defaults to False for quizzes and to
    /// True for regular polls
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allows_revoting: Option<bool>,
    /// Pass True if the poll options must be shown in random order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shuffle_options: Option<bool>,
    /// Pass True if answer options can be added to the poll after creation; not supported for anonymous
    /// polls and quizzes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_adding_options: Option<bool>,
    /// Pass True if poll results must be shown only after the poll closes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_results_until_closes: Option<bool>,
    /// Pass True if voting is limited to users who have been members of the chat where the poll is being
    /// sent for more than 24 hours; for channel chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members_only: Option<bool>,
    /// A JSON-serialized list of 0-12 two-letter ISO 3166-1 alpha-2 country codes indicating the
    /// countries from which users can vote in the poll; for channel chats only. Use “FT” as a country
    /// code to allow users with anonymous numbers to vote. If omitted or empty, then users from any
    /// country can participate in the poll.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_codes: Option<Vec<String>>,
    /// A JSON-serialized list of monotonically increasing 0-based identifiers of the correct answer
    /// options, required for polls in quiz mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correct_option_ids: Option<Vec<i64>>,
    /// Text that is shown when a user chooses an incorrect answer or taps on the lamp icon in a
    /// quiz-style poll, 0-200 characters with at most 2 line feeds after entities parsing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explanation: Option<String>,
    /// Mode for parsing entities in the explanation. See formatting options for more details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explanation_parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in the poll explanation. It can be
    /// specified instead of explanation_parse_mode .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explanation_entities: Option<Vec<MessageEntity>>,
    /// Media added to the quiz explanation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explanation_media: Option<InputPollMedia>,
    /// Amount of time in seconds the poll will be active after creation, 5-2628000. Can't be used
    /// together with close_date .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_period: Option<i64>,
    /// Point in time (Unix timestamp) when the poll will be automatically closed. Must be at least 5 and
    /// no more than 2628000 seconds in the future. Can't be used together with open_period .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub close_date: Option<i64>,
    /// Pass True if the poll needs to be immediately closed. This can be useful for poll preview.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_closed: Option<bool>,
    /// Description of the poll to be sent, 0-1024 characters after entities parsing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Mode for parsing entities in the poll description. See formatting options for more details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description_parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in the poll description, which can be
    /// specified instead of description_parse_mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description_entities: Option<Vec<MessageEntity>>,
    /// Media added to the poll description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media: Option<InputPollMedia>,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; for private chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// Additional interface options. A JSON-serialized object for an inline keyboard , custom reply
    /// keyboard , instructions to remove a reply keyboard or to force a reply from the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<ReplyMarkup>,
}

impl SendPollParams {
    /// Construct with the required parameters: `chat_id`, `question`, `options`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        question: impl Into<String>,
        options: Vec<InputPollOption>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            question: question.into(),
            question_parse_mode: None,
            question_entities: None,
            options,
            is_anonymous: None,
            r#type: None,
            allows_multiple_answers: None,
            allows_revoting: None,
            shuffle_options: None,
            allow_adding_options: None,
            hide_results_until_closes: None,
            members_only: None,
            country_codes: None,
            correct_option_ids: None,
            explanation: None,
            explanation_parse_mode: None,
            explanation_entities: None,
            explanation_media: None,
            open_period: None,
            close_date: None,
            is_closed: None,
            description: None,
            description_parse_mode: None,
            description_entities: None,
            media: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn question_parse_mode(mut self, value: impl Into<String>) -> Self {
        self.question_parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn question_entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.question_entities = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn is_anonymous(mut self, value: bool) -> Self {
        self.is_anonymous = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn type_(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allows_multiple_answers(mut self, value: bool) -> Self {
        self.allows_multiple_answers = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allows_revoting(mut self, value: bool) -> Self {
        self.allows_revoting = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn shuffle_options(mut self, value: bool) -> Self {
        self.shuffle_options = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_adding_options(mut self, value: bool) -> Self {
        self.allow_adding_options = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn hide_results_until_closes(mut self, value: bool) -> Self {
        self.hide_results_until_closes = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn members_only(mut self, value: bool) -> Self {
        self.members_only = Some(value);
        self
    }

    /// Sets `Array of String`.
    #[must_use]
    pub fn country_codes(mut self, value: Vec<String>) -> Self {
        self.country_codes = Some(value);
        self
    }

    /// Sets `Array of Integer`.
    #[must_use]
    pub fn correct_option_ids(mut self, value: Vec<i64>) -> Self {
        self.correct_option_ids = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn explanation(mut self, value: impl Into<String>) -> Self {
        self.explanation = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn explanation_parse_mode(mut self, value: impl Into<String>) -> Self {
        self.explanation_parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn explanation_entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.explanation_entities = Some(value);
        self
    }

    /// Sets `InputPollMedia`.
    #[must_use]
    pub fn explanation_media(mut self, value: InputPollMedia) -> Self {
        self.explanation_media = Some(value);
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn open_period(mut self, value: impl Into<i64>) -> Self {
        self.open_period = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn close_date(mut self, value: impl Into<i64>) -> Self {
        self.close_date = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn is_closed(mut self, value: bool) -> Self {
        self.is_closed = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn description_parse_mode(mut self, value: impl Into<String>) -> Self {
        self.description_parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn description_entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.description_entities = Some(value);
        self
    }

    /// Sets `InputPollMedia`.
    #[must_use]
    pub fn media(mut self, value: InputPollMedia) -> Self {
        self.media = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup or ReplyKeyboardMarkup or ReplyKeyboardRemove or ForceReply`.
    #[must_use]
    pub fn reply_markup(mut self, value: ReplyMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendRichMessage`](https://core.telegram.org/bots/api#sendrichmessage).
///
/// Use this method to send rich messages. If the message contains a block with a media element, then
/// the bot must have the right to send the media to the chat. On success, the sent Message is
/// returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendRichMessageParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent. Bot can
    /// send rich messages on behalf of a business account only if the corresponding user can send rich
    /// messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    /// The message to be sent
    pub rich_message: InputRichMessage,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; for private chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_post_parameters: Option<SuggestedPostParameters>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// Additional interface options. A JSON-serialized object for an inline keyboard , custom reply
    /// keyboard , instructions to remove a reply keyboard or to force a reply from the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<ReplyMarkup>,
}

impl SendRichMessageParams {
    /// Construct with the required parameters: `chat_id`, `rich_message`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, rich_message: InputRichMessage) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            rich_message,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `EphemeralMessageParameters`.
    #[must_use]
    pub fn ephemeral_message_parameters(mut self, value: EphemeralMessageParameters) -> Self {
        self.ephemeral_message_parameters = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `SuggestedPostParameters`.
    #[must_use]
    pub fn suggested_post_parameters(mut self, value: SuggestedPostParameters) -> Self {
        self.suggested_post_parameters = Some(value);
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup or ReplyKeyboardMarkup or ReplyKeyboardRemove or ForceReply`.
    #[must_use]
    pub fn reply_markup(mut self, value: ReplyMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendRichMessageDraft`](https://core.telegram.org/bots/api#sendrichmessagedraft).
///
/// Use this method to stream a partial rich message to a user while the message is being generated.
/// Note that the streamed draft is ephemeral and acts as a temporary 30-second preview - once the
/// output is finalized, you must call sendRichMessage with the complete message to persist it in the
/// user's chat. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SendRichMessageDraftParams {
    /// Unique identifier for the target private chat
    pub chat_id: i64,
    /// Unique identifier for the target message thread
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Unique identifier of the message draft; must be non-zero. Changes to drafts with the same
    /// identifier are animated. Otherwise, the draft is replaced without animation.
    pub draft_id: i64,
    /// The partial message to be streamed. Direct upload of new files and explicit upload of files by a
    /// URL isn't supported.
    pub rich_message: InputRichMessage,
    /// Pass True to show the user a button to stop further drafts. The bot will receive an Update
    /// “stopped_message_generation” if the user presses the button.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_stop: Option<bool>,
    /// Pass True to keep the draft in the chat when the button is pressed. The draft will still disappear
    /// after a short time or if the bot sends a message. To fully preserve the partial draft, the bot
    /// should send it as a new message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_on_stop: Option<bool>,
}

impl SendRichMessageDraftParams {
    /// Construct with the required parameters: `chat_id`, `draft_id`, `rich_message`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<i64>,
        draft_id: impl Into<i64>,
        rich_message: InputRichMessage,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id: None,
            draft_id: draft_id.into(),
            rich_message,
            can_stop: None,
            keep_on_stop: None,
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn can_stop(mut self, value: bool) -> Self {
        self.can_stop = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn keep_on_stop(mut self, value: bool) -> Self {
        self.keep_on_stop = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendSticker`](https://core.telegram.org/bots/api#sendsticker).
///
/// Use this method to send static .WEBP, animated .TGS, or video .WEBM stickers. On success, the sent
/// Message is returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendStickerParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    /// Sticker to send. Pass a file_id as String to send a file that exists on the Telegram servers
    /// (recommended), pass an HTTP URL as a String for Telegram to get a .WEBP sticker from the Internet,
    /// or upload a new .WEBP, .TGS, or .WEBM sticker using multipart/form-data. More information on
    /// Sending Files » . Video and animated stickers can't be sent via an HTTP URL.
    pub sticker: crate::input_file::InputFile,
    /// Emoji associated with the sticker; only for just uploaded stickers
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<String>,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; for private chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_post_parameters: Option<SuggestedPostParameters>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// Additional interface options. A JSON-serialized object for an inline keyboard , custom reply
    /// keyboard , instructions to remove a reply keyboard or to force a reply from the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<ReplyMarkup>,
}

impl SendStickerParams {
    /// Construct with the required parameters: `chat_id`, `sticker`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        sticker: impl Into<crate::input_file::InputFile>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            sticker: sticker.into(),
            emoji: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `EphemeralMessageParameters`.
    #[must_use]
    pub fn ephemeral_message_parameters(mut self, value: EphemeralMessageParameters) -> Self {
        self.ephemeral_message_parameters = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn emoji(mut self, value: impl Into<String>) -> Self {
        self.emoji = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `SuggestedPostParameters`.
    #[must_use]
    pub fn suggested_post_parameters(mut self, value: SuggestedPostParameters) -> Self {
        self.suggested_post_parameters = Some(value);
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup or ReplyKeyboardMarkup or ReplyKeyboardRemove or ForceReply`.
    #[must_use]
    pub fn reply_markup(mut self, value: ReplyMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendVenue`](https://core.telegram.org/bots/api#sendvenue).
///
/// Use this method to send information about a venue. On success, the sent Message is returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendVenueParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    /// Latitude of the venue
    pub latitude: f64,
    /// Longitude of the venue
    pub longitude: f64,
    /// Name of the venue
    pub title: String,
    /// Address of the venue
    pub address: String,
    /// Foursquare identifier of the venue
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foursquare_id: Option<String>,
    /// Foursquare type of the venue, if known. (For example, “arts_entertainment/default”,
    /// “arts_entertainment/aquarium” or “food/icecream”.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foursquare_type: Option<String>,
    /// Google Places identifier of the venue
    #[serde(skip_serializing_if = "Option::is_none")]
    pub google_place_id: Option<String>,
    /// Google Places type of the venue. (See supported types .)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub google_place_type: Option<String>,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; for private chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_post_parameters: Option<SuggestedPostParameters>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// Additional interface options. A JSON-serialized object for an inline keyboard , custom reply
    /// keyboard , instructions to remove a reply keyboard or to force a reply from the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<ReplyMarkup>,
}

impl SendVenueParams {
    /// Construct with the required parameters: `chat_id`, `latitude`, `longitude`, `title`, `address`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        latitude: impl Into<f64>,
        longitude: impl Into<f64>,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            latitude: latitude.into(),
            longitude: longitude.into(),
            title: title.into(),
            address: address.into(),
            foursquare_id: None,
            foursquare_type: None,
            google_place_id: None,
            google_place_type: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `EphemeralMessageParameters`.
    #[must_use]
    pub fn ephemeral_message_parameters(mut self, value: EphemeralMessageParameters) -> Self {
        self.ephemeral_message_parameters = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn foursquare_id(mut self, value: impl Into<String>) -> Self {
        self.foursquare_id = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn foursquare_type(mut self, value: impl Into<String>) -> Self {
        self.foursquare_type = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn google_place_id(mut self, value: impl Into<String>) -> Self {
        self.google_place_id = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn google_place_type(mut self, value: impl Into<String>) -> Self {
        self.google_place_type = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `SuggestedPostParameters`.
    #[must_use]
    pub fn suggested_post_parameters(mut self, value: SuggestedPostParameters) -> Self {
        self.suggested_post_parameters = Some(value);
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup or ReplyKeyboardMarkup or ReplyKeyboardRemove or ForceReply`.
    #[must_use]
    pub fn reply_markup(mut self, value: ReplyMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendVideo`](https://core.telegram.org/bots/api#sendvideo).
///
/// Use this method to send video files, Telegram clients support MPEG4 videos (other formats may be
/// sent as Document ). On success, the sent Message is returned. Bots can currently send video files
/// of up to 50 MB in size, this limit may be changed in the future.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendVideoParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    /// Video to send. Pass a file_id as String to send a video that exists on the Telegram servers
    /// (recommended), pass an HTTP URL as a String for Telegram to get a video from the Internet, or
    /// upload a new video using multipart/form-data. More information on Sending Files »
    pub video: crate::input_file::InputFile,
    /// Duration of sent video in seconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// Video width
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// Video height
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported
    /// server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A thumbnail's
    /// width and height should not exceed 320. Ignored if the file is not uploaded using
    /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
    /// pass “attach://<file_attach_name>” if the thumbnail was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files »
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::input_file::InputFile>,
    /// Cover for the video in the message. Pass a file_id to send a file that exists on the Telegram
    /// servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass
    /// “attach://<file_attach_name>” to upload a new one using multipart/form-data under
    /// <file_attach_name> name. More information on Sending Files »
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<crate::input_file::InputFile>,
    /// Start timestamp for the video in the message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_timestamp: Option<i64>,
    /// Video caption (may also be used when resending videos by file_id ), 0-1024 characters after
    /// entities parsing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Mode for parsing entities in the video caption. See formatting options for more details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Pass True if the caption must be shown above the message media
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Pass True if the video needs to be covered with a spoiler animation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
    /// Pass True if the uploaded video is suitable for streaming
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_streaming: Option<bool>,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; for private chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_post_parameters: Option<SuggestedPostParameters>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// Additional interface options. A JSON-serialized object for an inline keyboard , custom reply
    /// keyboard , instructions to remove a reply keyboard or to force a reply from the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<ReplyMarkup>,
}

impl SendVideoParams {
    /// Construct with the required parameters: `chat_id`, `video`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        video: impl Into<crate::input_file::InputFile>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            video: video.into(),
            duration: None,
            width: None,
            height: None,
            thumbnail: None,
            cover: None,
            start_timestamp: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            has_spoiler: None,
            supports_streaming: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `EphemeralMessageParameters`.
    #[must_use]
    pub fn ephemeral_message_parameters(mut self, value: EphemeralMessageParameters) -> Self {
        self.ephemeral_message_parameters = Some(value);
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn duration(mut self, value: impl Into<i64>) -> Self {
        self.duration = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn width(mut self, value: impl Into<i64>) -> Self {
        self.width = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn height(mut self, value: impl Into<i64>) -> Self {
        self.height = Some(value.into());
        self
    }

    /// Sets `InputFile or String`.
    #[must_use]
    pub fn thumbnail(mut self, value: impl Into<crate::input_file::InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }

    /// Sets `InputFile or String`.
    #[must_use]
    pub fn cover(mut self, value: impl Into<crate::input_file::InputFile>) -> Self {
        self.cover = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn start_timestamp(mut self, value: impl Into<i64>) -> Self {
        self.start_timestamp = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<String>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn caption_entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.caption_entities = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn has_spoiler(mut self, value: bool) -> Self {
        self.has_spoiler = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn supports_streaming(mut self, value: bool) -> Self {
        self.supports_streaming = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `SuggestedPostParameters`.
    #[must_use]
    pub fn suggested_post_parameters(mut self, value: SuggestedPostParameters) -> Self {
        self.suggested_post_parameters = Some(value);
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup or ReplyKeyboardMarkup or ReplyKeyboardRemove or ForceReply`.
    #[must_use]
    pub fn reply_markup(mut self, value: ReplyMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendVideoNote`](https://core.telegram.org/bots/api#sendvideonote).
///
/// Use this method to send a rounded square MPEG4 video of up to 1 minute long. On success, the sent
/// Message is returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendVideoNoteParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    /// Video note to send. Pass a file_id as String to send a video note that exists on the Telegram
    /// servers (recommended) or upload a new video using multipart/form-data. More information on Sending
    /// Files » . Sending video notes by a URL is currently unsupported.
    pub video_note: crate::input_file::InputFile,
    /// Duration of sent video in seconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// Video width and height, i.e. diameter of the video message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<i64>,
    /// Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported
    /// server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A thumbnail's
    /// width and height should not exceed 320. Ignored if the file is not uploaded using
    /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
    /// pass “attach://<file_attach_name>” if the thumbnail was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files »
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::input_file::InputFile>,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; for private chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_post_parameters: Option<SuggestedPostParameters>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// Additional interface options. A JSON-serialized object for an inline keyboard , custom reply
    /// keyboard , instructions to remove a reply keyboard or to force a reply from the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<ReplyMarkup>,
}

impl SendVideoNoteParams {
    /// Construct with the required parameters: `chat_id`, `video_note`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        video_note: impl Into<crate::input_file::InputFile>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            video_note: video_note.into(),
            duration: None,
            length: None,
            thumbnail: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `EphemeralMessageParameters`.
    #[must_use]
    pub fn ephemeral_message_parameters(mut self, value: EphemeralMessageParameters) -> Self {
        self.ephemeral_message_parameters = Some(value);
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn duration(mut self, value: impl Into<i64>) -> Self {
        self.duration = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn length(mut self, value: impl Into<i64>) -> Self {
        self.length = Some(value.into());
        self
    }

    /// Sets `InputFile or String`.
    #[must_use]
    pub fn thumbnail(mut self, value: impl Into<crate::input_file::InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `SuggestedPostParameters`.
    #[must_use]
    pub fn suggested_post_parameters(mut self, value: SuggestedPostParameters) -> Self {
        self.suggested_post_parameters = Some(value);
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup or ReplyKeyboardMarkup or ReplyKeyboardRemove or ForceReply`.
    #[must_use]
    pub fn reply_markup(mut self, value: ReplyMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`sendVoice`](https://core.telegram.org/bots/api#sendvoice).
///
/// Use this method to send audio files, if you want Telegram clients to display the file as a
/// playable voice message. For this to work, your audio must be in an .OGG file encoded with OPUS, or
/// in .MP3 format, or in .M4A format (other formats may be sent as Audio or Document ). On success,
/// the sent Message is returned. Bots can currently send voice messages of up to 50 MB in size, this
/// limit may be changed in the future.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendVoiceParams {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic_id: Option<i64>,
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    /// Audio file to send. Pass a file_id as String to send a file that exists on the Telegram servers
    /// (recommended), pass an HTTP URL as a String for Telegram to get a file from the Internet, or
    /// upload a new one using multipart/form-data. More information on Sending Files »
    pub voice: crate::input_file::InputFile,
    /// Voice message caption, 0-1024 characters after entities parsing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Mode for parsing entities in the voice message caption. See formatting options for more details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Duration of the voice message in seconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// Sends the message silently . Users will receive a notification with no sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_notification: Option<bool>,
    /// Protects the contents of the sent message from forwarding and saving
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protect_content: Option<bool>,
    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_paid_broadcast: Option<bool>,
    /// Unique identifier of the message effect to be added to the message; for private chats only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_effect_id: Option<String>,
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_post_parameters: Option<SuggestedPostParameters>,
    /// Description of the message to reply to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parameters: Option<ReplyParameters>,
    /// Additional interface options. A JSON-serialized object for an inline keyboard , custom reply
    /// keyboard , instructions to remove a reply keyboard or to force a reply from the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<ReplyMarkup>,
}

impl SendVoiceParams {
    /// Construct with the required parameters: `chat_id`, `voice`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        voice: impl Into<crate::input_file::InputFile>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            voice: voice.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            duration: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.message_thread_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.direct_messages_topic_id = Some(value.into());
        self
    }

    /// Sets `EphemeralMessageParameters`.
    #[must_use]
    pub fn ephemeral_message_parameters(mut self, value: EphemeralMessageParameters) -> Self {
        self.ephemeral_message_parameters = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<String>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// Sets `Array of MessageEntity`.
    #[must_use]
    pub fn caption_entities(mut self, value: Vec<MessageEntity>) -> Self {
        self.caption_entities = Some(value);
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn duration(mut self, value: impl Into<i64>) -> Self {
        self.duration = Some(value.into());
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets `SuggestedPostParameters`.
    #[must_use]
    pub fn suggested_post_parameters(mut self, value: SuggestedPostParameters) -> Self {
        self.suggested_post_parameters = Some(value);
        self
    }

    /// Sets `ReplyParameters`.
    #[must_use]
    pub fn reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets `InlineKeyboardMarkup or ReplyKeyboardMarkup or ReplyKeyboardRemove or ForceReply`.
    #[must_use]
    pub fn reply_markup(mut self, value: ReplyMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`setBusinessAccountBio`](https://core.telegram.org/bots/api#setbusinessaccountbio).
///
/// Changes the bio of a managed business account. Requires the can_change_bio business bot right.
/// Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetBusinessAccountBioParams {
    /// Unique identifier of the business connection
    pub business_connection_id: String,
    /// The new value of the bio for the business account; 0-140 characters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bio: Option<String>,
}

impl SetBusinessAccountBioParams {
    /// Construct with the required parameters: `business_connection_id`.
    #[must_use]
    pub fn new(business_connection_id: impl Into<String>) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            bio: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn bio(mut self, value: impl Into<String>) -> Self {
        self.bio = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`setBusinessAccountGiftSettings`](https://core.telegram.org/bots/api#setbusinessaccountgiftsettings).
///
/// Changes the privacy settings pertaining to incoming gifts in a managed business account. Requires
/// the can_change_gift_settings business bot right. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetBusinessAccountGiftSettingsParams {
    /// Unique identifier of the business connection
    pub business_connection_id: String,
    /// Pass True if a button for sending a gift to the user or by the business account must always be
    /// shown in the input field
    pub show_gift_button: bool,
    /// Types of gifts accepted by the business account
    pub accepted_gift_types: AcceptedGiftTypes,
}

impl SetBusinessAccountGiftSettingsParams {
    /// Construct with the required parameters: `business_connection_id`, `show_gift_button`, `accepted_gift_types`.
    #[must_use]
    pub fn new(
        business_connection_id: impl Into<String>,
        show_gift_button: bool,
        accepted_gift_types: AcceptedGiftTypes,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            show_gift_button,
            accepted_gift_types,
        }
    }
}

/// Parameters for Telegram [`setBusinessAccountName`](https://core.telegram.org/bots/api#setbusinessaccountname).
///
/// Changes the first and last name of a managed business account. Requires the can_change_name
/// business bot right. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetBusinessAccountNameParams {
    /// Unique identifier of the business connection
    pub business_connection_id: String,
    /// The new value of the first name for the business account; 1-64 characters
    pub first_name: String,
    /// The new value of the last name for the business account; 0-64 characters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
}

impl SetBusinessAccountNameParams {
    /// Construct with the required parameters: `business_connection_id`, `first_name`.
    #[must_use]
    pub fn new(business_connection_id: impl Into<String>, first_name: impl Into<String>) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            first_name: first_name.into(),
            last_name: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`setBusinessAccountProfilePhoto`](https://core.telegram.org/bots/api#setbusinessaccountprofilephoto).
///
/// Changes the profile photo of a managed business account. Requires the can_edit_profile_photo
/// business bot right. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SetBusinessAccountProfilePhotoParams {
    /// Unique identifier of the business connection
    pub business_connection_id: String,
    /// The new profile photo to set
    pub photo: InputProfilePhoto,
    /// Pass True to set the public photo, which will be visible even if the main photo is hidden by the
    /// business account's privacy settings. An account can have only one public photo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_public: Option<bool>,
}

impl SetBusinessAccountProfilePhotoParams {
    /// Construct with the required parameters: `business_connection_id`, `photo`.
    #[must_use]
    pub fn new(business_connection_id: impl Into<String>, photo: InputProfilePhoto) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            photo,
            is_public: None,
        }
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn is_public(mut self, value: bool) -> Self {
        self.is_public = Some(value);
        self
    }
}

/// Parameters for Telegram [`setBusinessAccountUsername`](https://core.telegram.org/bots/api#setbusinessaccountusername).
///
/// Changes the username of a managed business account. Requires the can_change_username business bot
/// right. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetBusinessAccountUsernameParams {
    /// Unique identifier of the business connection
    pub business_connection_id: String,
    /// The new value of the username for the business account; 0-32 characters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
}

impl SetBusinessAccountUsernameParams {
    /// Construct with the required parameters: `business_connection_id`.
    #[must_use]
    pub fn new(business_connection_id: impl Into<String>) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            username: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`setChatAdministratorCustomTitle`](https://core.telegram.org/bots/api#setchatadministratorcustomtitle).
///
/// Use this method to set a custom title for an administrator in a supergroup promoted by the bot.
/// Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SetChatAdministratorCustomTitleParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier of the target user
    pub user_id: i64,
    /// New custom title for the administrator; 0-16 characters, emoji are not allowed
    pub custom_title: String,
}

impl SetChatAdministratorCustomTitleParams {
    /// Construct with the required parameters: `chat_id`, `user_id`, `custom_title`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        user_id: impl Into<i64>,
        custom_title: impl Into<String>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id: user_id.into(),
            custom_title: custom_title.into(),
        }
    }
}

/// Parameters for Telegram [`setChatDescription`](https://core.telegram.org/bots/api#setchatdescription).
///
/// Use this method to change the description of a group, a supergroup or a channel. The bot must be
/// an administrator in the chat for this to work and must have the appropriate administrator rights.
/// Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SetChatDescriptionParams {
    /// Unique identifier for the target chat or username of the target channel in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// New chat description, 0-255 characters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl SetChatDescriptionParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
            description: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`setChatMemberTag`](https://core.telegram.org/bots/api#setchatmembertag).
///
/// Use this method to set a tag for a regular member in a group or a supergroup. The bot must be an
/// administrator in the chat for this to work and must have the can_manage_tags administrator right.
/// Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SetChatMemberTagParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier of the target user
    pub user_id: i64,
    /// New tag for the member; 0-16 characters, emoji are not allowed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
}

impl SetChatMemberTagParams {
    /// Construct with the required parameters: `chat_id`, `user_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, user_id: impl Into<i64>) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id: user_id.into(),
            tag: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn tag(mut self, value: impl Into<String>) -> Self {
        self.tag = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`setChatMenuButton`](https://core.telegram.org/bots/api#setchatmenubutton).
///
/// Use this method to change the bot's menu button in a private chat, or the default menu button.
/// Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetChatMenuButtonParams {
    /// Unique identifier for the target private chat. If not specified, the bot's default menu button
    /// will be changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_id: Option<i64>,
    /// A JSON-serialized object for the bot's new menu button. Defaults to MenuButtonDefault .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub menu_button: Option<MenuButton>,
}

impl SetChatMenuButtonParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            chat_id: None,
            menu_button: None,
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn chat_id(mut self, value: impl Into<i64>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// Sets `MenuButton`.
    #[must_use]
    pub fn menu_button(mut self, value: MenuButton) -> Self {
        self.menu_button = Some(value);
        self
    }
}

/// Parameters for Telegram [`setChatPermissions`](https://core.telegram.org/bots/api#setchatpermissions).
///
/// Use this method to set default chat permissions for all members. The bot must be an administrator
/// in the group or a supergroup for this to work and must have the can_restrict_members administrator
/// rights. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SetChatPermissionsParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// A JSON-serialized object for new default chat permissions
    pub permissions: ChatPermissions,
    /// Pass True if chat permissions are set independently. Otherwise, the can_send_other_messages and
    /// can_add_web_page_previews permissions will imply the can_send_messages , can_send_audios ,
    /// can_send_documents , can_send_photos , can_send_videos , can_send_video_notes , and
    /// can_send_voice_notes permissions; the can_send_polls permission will imply the can_send_messages
    /// permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_independent_chat_permissions: Option<bool>,
}

impl SetChatPermissionsParams {
    /// Construct with the required parameters: `chat_id`, `permissions`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, permissions: ChatPermissions) -> Self {
        Self {
            chat_id: chat_id.into(),
            permissions,
            use_independent_chat_permissions: None,
        }
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn use_independent_chat_permissions(mut self, value: bool) -> Self {
        self.use_independent_chat_permissions = Some(value);
        self
    }
}

/// Parameters for Telegram [`setChatPhoto`](https://core.telegram.org/bots/api#setchatphoto).
///
/// Use this method to set a new profile photo for the chat. Photos can't be changed for private
/// chats. The bot must be an administrator in the chat for this to work and must have the appropriate
/// administrator rights. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SetChatPhotoParams {
    /// Unique identifier for the target chat or username of the target channel in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// New chat photo, uploaded using multipart/form-data
    pub photo: crate::input_file::InputFile,
}

impl SetChatPhotoParams {
    /// Construct with the required parameters: `chat_id`, `photo`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        photo: impl Into<crate::input_file::InputFile>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            photo: photo.into(),
        }
    }
}

/// Parameters for Telegram [`setChatStickerSet`](https://core.telegram.org/bots/api#setchatstickerset).
///
/// Use this method to set a new group sticker set for a supergroup. The bot must be an administrator
/// in the chat for this to work and must have the appropriate administrator rights. Use the field
/// can_set_sticker_set optionally returned in getChat requests to check if the bot can use this
/// method. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SetChatStickerSetParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Name of the sticker set to be set as the group sticker set
    pub sticker_set_name: String,
}

impl SetChatStickerSetParams {
    /// Construct with the required parameters: `chat_id`, `sticker_set_name`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        sticker_set_name: impl Into<String>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            sticker_set_name: sticker_set_name.into(),
        }
    }
}

/// Parameters for Telegram [`setChatTitle`](https://core.telegram.org/bots/api#setchattitle).
///
/// Use this method to change the title of a chat. Titles can't be changed for private chats. The bot
/// must be an administrator in the chat for this to work and must have the appropriate administrator
/// rights. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SetChatTitleParams {
    /// Unique identifier for the target chat or username of the target channel in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// New chat title, 1-128 characters
    pub title: String,
}

impl SetChatTitleParams {
    /// Construct with the required parameters: `chat_id`, `title`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, title: impl Into<String>) -> Self {
        Self {
            chat_id: chat_id.into(),
            title: title.into(),
        }
    }
}

/// Parameters for Telegram [`setCustomEmojiStickerSetThumbnail`](https://core.telegram.org/bots/api#setcustomemojistickersetthumbnail).
///
/// Use this method to set the thumbnail of a custom emoji sticker set. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetCustomEmojiStickerSetThumbnailParams {
    /// Sticker set name
    pub name: String,
    /// Custom emoji identifier of a sticker from the sticker set; pass an empty string to drop the
    /// thumbnail and use the first sticker as the thumbnail
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_emoji_id: Option<String>,
}

impl SetCustomEmojiStickerSetThumbnailParams {
    /// Construct with the required parameters: `name`.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            custom_emoji_id: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.custom_emoji_id = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`setGameScore`](https://core.telegram.org/bots/api#setgamescore).
///
/// Use this method to set the score of the specified user in a game message. On success, if the
/// message is not an inline message, the Message is returned, otherwise True is returned. Returns an
/// error, if the new score is not greater than the user's current score in the chat and force is
/// False .
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetGameScoreParams {
    /// User identifier
    pub user_id: i64,
    /// New score, must be non-negative
    pub score: i64,
    /// Pass True if the high score is allowed to decrease. This can be useful when fixing mistakes or
    /// banning cheaters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force: Option<bool>,
    /// Pass True if the game message should not be automatically edited to include the current scoreboard
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_edit_message: Option<bool>,
    /// Required if inline_message_id is not specified. Unique identifier for the target chat.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_id: Option<i64>,
    /// Required if inline_message_id is not specified. Identifier of the sent message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<i64>,
    /// Required if chat_id and message_id are not specified. Identifier of the inline message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
}

impl SetGameScoreParams {
    /// Construct with the required parameters: `user_id`, `score`.
    #[must_use]
    pub fn new(user_id: impl Into<i64>, score: impl Into<i64>) -> Self {
        Self {
            user_id: user_id.into(),
            score: score.into(),
            force: None,
            disable_edit_message: None,
            chat_id: None,
            message_id: None,
            inline_message_id: None,
        }
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn force(mut self, value: bool) -> Self {
        self.force = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn disable_edit_message(mut self, value: bool) -> Self {
        self.disable_edit_message = Some(value);
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn chat_id(mut self, value: impl Into<i64>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.message_id = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inline_message_id = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`setManagedBotAccessSettings`](https://core.telegram.org/bots/api#setmanagedbotaccesssettings).
///
/// Use this method to change the access settings of a managed bot. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetManagedBotAccessSettingsParams {
    /// User identifier of the managed bot whose access settings will be changed
    pub user_id: i64,
    /// Pass True if only selected users can access the bot. The bot's owner can always access it.
    pub is_access_restricted: bool,
    /// A JSON-serialized list of up to 10 identifiers of users who will have access to the bot in
    /// addition to its owner. Ignored if is_access_restricted is False .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub added_user_ids: Option<Vec<i64>>,
}

impl SetManagedBotAccessSettingsParams {
    /// Construct with the required parameters: `user_id`, `is_access_restricted`.
    #[must_use]
    pub fn new(user_id: impl Into<i64>, is_access_restricted: bool) -> Self {
        Self {
            user_id: user_id.into(),
            is_access_restricted,
            added_user_ids: None,
        }
    }

    /// Sets `Array of Integer`.
    #[must_use]
    pub fn added_user_ids(mut self, value: Vec<i64>) -> Self {
        self.added_user_ids = Some(value);
        self
    }
}

/// Parameters for Telegram [`setMessageReaction`](https://core.telegram.org/bots/api#setmessagereaction).
///
/// Use this method to change the chosen reactions on a message. Service messages of some types can't
/// be reacted to. Automatically forwarded messages from a channel to its discussion group have the
/// same available reactions as messages in the channel. Bots can't use paid reactions. Returns True
/// on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SetMessageReactionParams {
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Identifier of the target message. If the message belongs to a media group, the reaction is set to
    /// the first non-deleted message in the group instead.
    pub message_id: i64,
    /// A JSON-serialized list of reaction types to set on the message. Currently, as non-premium users,
    /// bots can set up to one reaction per message. A custom emoji reaction can be used if it is either
    /// already present on the message or explicitly allowed by chat administrators. Paid reactions can't
    /// be used by bots.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reaction: Option<Vec<ReactionType>>,
    /// Pass True to set the reaction with a big animation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_big: Option<bool>,
}

impl SetMessageReactionParams {
    /// Construct with the required parameters: `chat_id`, `message_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, message_id: impl Into<i64>) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_id: message_id.into(),
            reaction: None,
            is_big: None,
        }
    }

    /// Sets `Array of ReactionType`.
    #[must_use]
    pub fn reaction(mut self, value: Vec<ReactionType>) -> Self {
        self.reaction = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn is_big(mut self, value: bool) -> Self {
        self.is_big = Some(value);
        self
    }
}

/// Parameters for Telegram [`setMyCommands`](https://core.telegram.org/bots/api#setmycommands).
///
/// Use this method to change the list of the bot's commands. See this manual for more details about
/// bot commands. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetMyCommandsParams {
    /// A JSON-serialized list of bot commands to be set as the list of the bot's commands. At most 100
    /// commands can be specified.
    pub commands: Vec<BotCommand>,
    /// A JSON-serialized object, describing scope of users for which the commands are relevant. Defaults
    /// to BotCommandScopeDefault .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<BotCommandScope>,
    /// A two-letter ISO 639-1 language code. If empty, commands will be applied to all users from the
    /// given scope, for whose language there are no dedicated commands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
}

impl SetMyCommandsParams {
    /// Construct with the required parameters: `commands`.
    #[must_use]
    pub fn new(commands: Vec<BotCommand>) -> Self {
        Self {
            commands,
            scope: None,
            language_code: None,
        }
    }

    /// Sets `BotCommandScope`.
    #[must_use]
    pub fn scope(mut self, value: BotCommandScope) -> Self {
        self.scope = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`setMyDefaultAdministratorRights`](https://core.telegram.org/bots/api#setmydefaultadministratorrights).
///
/// Use this method to change the default administrator rights requested by the bot when it's added as
/// an administrator to groups or channels. These rights will be suggested to users, but they are free
/// to modify the list before adding the bot. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetMyDefaultAdministratorRightsParams {
    /// A JSON-serialized object describing new default administrator rights. If not specified, the
    /// default administrator rights will be cleared.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rights: Option<ChatAdministratorRights>,
    /// Pass True to change the default administrator rights of the bot in channels. Otherwise, the
    /// default administrator rights of the bot for groups and supergroups will be changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub for_channels: Option<bool>,
}

impl SetMyDefaultAdministratorRightsParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            rights: None,
            for_channels: None,
        }
    }

    /// Sets `ChatAdministratorRights`.
    #[must_use]
    pub fn rights(mut self, value: ChatAdministratorRights) -> Self {
        self.rights = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn for_channels(mut self, value: bool) -> Self {
        self.for_channels = Some(value);
        self
    }
}

/// Parameters for Telegram [`setMyDescription`](https://core.telegram.org/bots/api#setmydescription).
///
/// Use this method to change the bot's description, which is shown in the chat with the bot if the
/// chat is empty. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetMyDescriptionParams {
    /// New bot description; 0-512 characters. Pass an empty string to remove the dedicated description
    /// for the given language.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// A two-letter ISO 639-1 language code. If empty, the description will be applied to all users for
    /// whose language there is no dedicated description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
}

impl SetMyDescriptionParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            description: None,
            language_code: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`setMyName`](https://core.telegram.org/bots/api#setmyname).
///
/// Use this method to change the bot's name. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetMyNameParams {
    /// New bot name; 0-64 characters. Pass an empty string to remove the dedicated name for the given
    /// language.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// A two-letter ISO 639-1 language code. If empty, the name will be shown to all users for whose
    /// language there is no dedicated name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
}

impl SetMyNameParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            name: None,
            language_code: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`setMyProfilePhoto`](https://core.telegram.org/bots/api#setmyprofilephoto).
///
/// Changes the profile photo of the bot. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SetMyProfilePhotoParams {
    /// The new profile photo to set
    pub photo: InputProfilePhoto,
}

impl SetMyProfilePhotoParams {
    /// Construct with the required parameters: `photo`.
    #[must_use]
    pub fn new(photo: InputProfilePhoto) -> Self {
        Self { photo }
    }
}

/// Parameters for Telegram [`setMyShortDescription`](https://core.telegram.org/bots/api#setmyshortdescription).
///
/// Use this method to change the bot's short description, which is shown on the bot's profile page
/// and is sent together with the link when users share the bot. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetMyShortDescriptionParams {
    /// New short description for the bot; 0-120 characters. Pass an empty string to remove the dedicated
    /// short description for the given language.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_description: Option<String>,
    /// A two-letter ISO 639-1 language code. If empty, the short description will be applied to all users
    /// for whose language there is no dedicated short description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
}

impl SetMyShortDescriptionParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            short_description: None,
            language_code: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn short_description(mut self, value: impl Into<String>) -> Self {
        self.short_description = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`setPassportDataErrors`](https://core.telegram.org/bots/api#setpassportdataerrors).
///
/// Informs a user that some of the Telegram Passport elements they provided contains errors. The user
/// will not be able to re-submit their Passport to you until the errors are fixed (the contents of
/// the field for which you returned the error must change). Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetPassportDataErrorsParams {
    /// User identifier
    pub user_id: i64,
    /// A JSON-serialized Array describing the errors
    pub errors: Vec<PassportElementError>,
}

impl SetPassportDataErrorsParams {
    /// Construct with the required parameters: `user_id`, `errors`.
    #[must_use]
    pub fn new(user_id: impl Into<i64>, errors: Vec<PassportElementError>) -> Self {
        Self {
            user_id: user_id.into(),
            errors,
        }
    }
}

/// Parameters for Telegram [`setStickerEmojiList`](https://core.telegram.org/bots/api#setstickeremojilist).
///
/// Use this method to change the list of emoji assigned to a regular or custom emoji sticker. The
/// sticker must belong to a sticker set created by the bot. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetStickerEmojiListParams {
    /// File identifier of the sticker
    pub sticker: String,
    /// A JSON-serialized list of 1-20 emoji associated with the sticker
    pub emoji_list: Vec<String>,
}

impl SetStickerEmojiListParams {
    /// Construct with the required parameters: `sticker`, `emoji_list`.
    #[must_use]
    pub fn new(sticker: impl Into<String>, emoji_list: Vec<String>) -> Self {
        Self {
            sticker: sticker.into(),
            emoji_list,
        }
    }
}

/// Parameters for Telegram [`setStickerKeywords`](https://core.telegram.org/bots/api#setstickerkeywords).
///
/// Use this method to change search keywords assigned to a regular or custom emoji sticker. The
/// sticker must belong to a sticker set created by the bot. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetStickerKeywordsParams {
    /// File identifier of the sticker
    pub sticker: String,
    /// A JSON-serialized list of 0-20 search keywords for the sticker with total length of up to 64
    /// characters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keywords: Option<Vec<String>>,
}

impl SetStickerKeywordsParams {
    /// Construct with the required parameters: `sticker`.
    #[must_use]
    pub fn new(sticker: impl Into<String>) -> Self {
        Self {
            sticker: sticker.into(),
            keywords: None,
        }
    }

    /// Sets `Array of String`.
    #[must_use]
    pub fn keywords(mut self, value: Vec<String>) -> Self {
        self.keywords = Some(value);
        self
    }
}

/// Parameters for Telegram [`setStickerMaskPosition`](https://core.telegram.org/bots/api#setstickermaskposition).
///
/// Use this method to change the mask position of a mask sticker. The sticker must belong to a
/// sticker set that was created by the bot. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetStickerMaskPositionParams {
    /// File identifier of the sticker
    pub sticker: String,
    /// A JSON-serialized object with the position where the mask should be placed on faces. Omit the
    /// parameter to remove the mask position.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mask_position: Option<MaskPosition>,
}

impl SetStickerMaskPositionParams {
    /// Construct with the required parameters: `sticker`.
    #[must_use]
    pub fn new(sticker: impl Into<String>) -> Self {
        Self {
            sticker: sticker.into(),
            mask_position: None,
        }
    }

    /// Sets `MaskPosition`.
    #[must_use]
    pub fn mask_position(mut self, value: MaskPosition) -> Self {
        self.mask_position = Some(value);
        self
    }
}

/// Parameters for Telegram [`setStickerPositionInSet`](https://core.telegram.org/bots/api#setstickerpositioninset).
///
/// Use this method to move a sticker in a set created by the bot to a specific position. Returns True
/// on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetStickerPositionInSetParams {
    /// File identifier of the sticker
    pub sticker: String,
    /// New sticker position in the set, zero-based
    pub position: i64,
}

impl SetStickerPositionInSetParams {
    /// Construct with the required parameters: `sticker`, `position`.
    #[must_use]
    pub fn new(sticker: impl Into<String>, position: impl Into<i64>) -> Self {
        Self {
            sticker: sticker.into(),
            position: position.into(),
        }
    }
}

/// Parameters for Telegram [`setStickerSetThumbnail`](https://core.telegram.org/bots/api#setstickersetthumbnail).
///
/// Use this method to set the thumbnail of a regular or mask sticker set. The format of the thumbnail
/// file must match the format of the stickers in the set. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetStickerSetThumbnailParams {
    /// Sticker set name
    pub name: String,
    /// User identifier of the sticker set owner
    pub user_id: i64,
    /// A .WEBP or .PNG image with the thumbnail, must be up to 128 kilobytes in size and have a width and
    /// height of exactly 100px, or a .TGS animation with a thumbnail up to 32 kilobytes in size (see
    /// https://core.telegram.org/stickers#animation-requirements for animated sticker technical
    /// requirements), or a .WEBM video with the thumbnail up to 32 kilobytes in size; see
    /// https://core.telegram.org/stickers#video-requirements for video sticker technical requirements.
    /// Pass a file_id as a String to send a file that already exists on the Telegram servers, pass an
    /// HTTP URL as a String for Telegram to get a file from the Internet, or upload a new one using
    /// multipart/form-data. More information on Sending Files » . Animated and video sticker set
    /// thumbnails can't be uploaded via HTTP URL. If omitted, then the thumbnail is dropped and the first
    /// sticker is used as the thumbnail.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::input_file::InputFile>,
    /// Format of the thumbnail, must be one of “static” for a .WEBP or .PNG image, “animated” for a .TGS
    /// animation, or “video” for a .WEBM video
    pub format: String,
}

impl SetStickerSetThumbnailParams {
    /// Construct with the required parameters: `name`, `user_id`, `format`.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        user_id: impl Into<i64>,
        format: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            user_id: user_id.into(),
            thumbnail: None,
            format: format.into(),
        }
    }

    /// Sets `InputFile or String`.
    #[must_use]
    pub fn thumbnail(mut self, value: impl Into<crate::input_file::InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`setStickerSetTitle`](https://core.telegram.org/bots/api#setstickersettitle).
///
/// Use this method to set the title of a created sticker set. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetStickerSetTitleParams {
    /// Sticker set name
    pub name: String,
    /// Sticker set title, 1-64 characters
    pub title: String,
}

impl SetStickerSetTitleParams {
    /// Construct with the required parameters: `name`, `title`.
    #[must_use]
    pub fn new(name: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            title: title.into(),
        }
    }
}

/// Parameters for Telegram [`setUserEmojiStatus`](https://core.telegram.org/bots/api#setuseremojistatus).
///
/// Changes the emoji status for a given user that previously allowed the bot to manage their emoji
/// status via the Mini App method requestEmojiStatusAccess . Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetUserEmojiStatusParams {
    /// Unique identifier of the target user
    pub user_id: i64,
    /// Custom emoji identifier of the emoji status to set. Pass an empty string to remove the status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji_status_custom_emoji_id: Option<String>,
    /// Expiration date of the emoji status, if any
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji_status_expiration_date: Option<i64>,
}

impl SetUserEmojiStatusParams {
    /// Construct with the required parameters: `user_id`.
    #[must_use]
    pub fn new(user_id: impl Into<i64>) -> Self {
        Self {
            user_id: user_id.into(),
            emoji_status_custom_emoji_id: None,
            emoji_status_expiration_date: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn emoji_status_custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.emoji_status_custom_emoji_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn emoji_status_expiration_date(mut self, value: impl Into<i64>) -> Self {
        self.emoji_status_expiration_date = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`setWebhook`](https://core.telegram.org/bots/api#setwebhook).
///
/// Use this method to specify a URL and receive incoming updates via an outgoing webhook. Whenever
/// there is an update for the bot, we will send an HTTPS POST request to the specified URL,
/// containing a JSON-serialized Update . In case of an unsuccessful request (a request with response
/// HTTP status code different from 2XY ), we will repeat the request and give up after a reasonable
/// amount of attempts. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetWebhookParams {
    /// HTTPS URL to send updates to. Use an empty string to remove webhook integration.
    pub url: String,
    /// Upload your public key certificate so that the root certificate in use can be checked. See our
    /// self-signed guide for details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate: Option<crate::input_file::InputFile>,
    /// The fixed IP address which will be used to send webhook requests instead of the IP address
    /// resolved through DNS
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// The maximum allowed number of simultaneous HTTPS connections to the webhook for update delivery,
    /// 1-100. Defaults to 40 . Use lower values to limit the load on your bot's server, and higher values
    /// to increase your bot's throughput.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_connections: Option<i64>,
    /// A JSON-serialized list of the update types you want your bot to receive. For example, specify
    /// ["message", "edited_channel_post", "callback_query"] to only receive updates of these types. See
    /// Update for a complete list of available update types. Specify an empty list to receive all update
    /// types except chat_member , message_reaction , and message_reaction_count (default). If not
    /// specified, the previous setting will be used. Please note that this parameter doesn't affect
    /// updates created before the call to the setWebhook, so unwanted updates may be received for a short
    /// period of time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_updates: Option<Vec<String>>,
    /// Pass True to drop all pending updates
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drop_pending_updates: Option<bool>,
    /// A secret token to be sent in a header “X-Telegram-Bot-Api-Secret-Token” in every webhook request,
    /// 1-256 characters. Only characters A-Z , a-z , 0-9 , _ and - are allowed. The header is useful to
    /// ensure that the request comes from a webhook set by you.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret_token: Option<String>,
}

impl SetWebhookParams {
    /// Construct with the required parameters: `url`.
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            certificate: None,
            ip_address: None,
            max_connections: None,
            allowed_updates: None,
            drop_pending_updates: None,
            secret_token: None,
        }
    }

    /// Sets `InputFile`.
    #[must_use]
    pub fn certificate(mut self, value: impl Into<crate::input_file::InputFile>) -> Self {
        self.certificate = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn ip_address(mut self, value: impl Into<String>) -> Self {
        self.ip_address = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn max_connections(mut self, value: impl Into<i64>) -> Self {
        self.max_connections = Some(value.into());
        self
    }

    /// Sets `Array of String`.
    #[must_use]
    pub fn allowed_updates(mut self, value: Vec<String>) -> Self {
        self.allowed_updates = Some(value);
        self
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn drop_pending_updates(mut self, value: bool) -> Self {
        self.drop_pending_updates = Some(value);
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn secret_token(mut self, value: impl Into<String>) -> Self {
        self.secret_token = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`stopMessageLiveLocation`](https://core.telegram.org/bots/api#stopmessagelivelocation).
///
/// Use this method to stop updating a live location message before live_period expires. On success,
/// if the message is not an inline message, the edited Message is returned, otherwise True is
/// returned.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct StopMessageLiveLocationParams {
    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Required if inline_message_id is not specified. Unique identifier for the target chat or username
    /// of the target bot, supergroup or channel in the format @username .
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_id: Option<crate::chat_id::ChatId>,
    /// Required if inline_message_id is not specified. Identifier of the message with live location to
    /// stop.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<i64>,
    /// Required if chat_id and message_id are not specified. Identifier of the inline message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
    /// A JSON-serialized object for a new inline keyboard
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
}

impl StopMessageLiveLocationParams {
    /// Construct with the required parameters (none): every option starts unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            business_connection_id: None,
            chat_id: None,
            message_id: None,
            inline_message_id: None,
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer or String`.
    #[must_use]
    pub fn chat_id(mut self, value: impl Into<crate::chat_id::ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.message_id = Some(value.into());
        self
    }

    /// Sets `String`.
    #[must_use]
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inline_message_id = Some(value.into());
        self
    }

    /// Sets `InlineKeyboardMarkup`.
    #[must_use]
    pub fn reply_markup(mut self, value: InlineKeyboardMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`stopPoll`](https://core.telegram.org/bots/api#stoppoll).
///
/// Use this method to stop a poll which was sent by the bot. On success, the stopped Poll is
/// returned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StopPollParams {
    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Identifier of the original message with the poll
    pub message_id: i64,
    /// A JSON-serialized object for a new message inline keyboard
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
}

impl StopPollParams {
    /// Construct with the required parameters: `chat_id`, `message_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, message_id: impl Into<i64>) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_id: message_id.into(),
            reply_markup: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `InlineKeyboardMarkup`.
    #[must_use]
    pub fn reply_markup(mut self, value: InlineKeyboardMarkup) -> Self {
        self.reply_markup = Some(value);
        self
    }
}

/// Parameters for Telegram [`transferBusinessAccountStars`](https://core.telegram.org/bots/api#transferbusinessaccountstars).
///
/// Transfers Telegram Stars from the business account balance to the bot's balance. Requires the
/// can_transfer_stars business bot right. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct TransferBusinessAccountStarsParams {
    /// Unique identifier of the business connection
    pub business_connection_id: String,
    /// Number of Telegram Stars to transfer; 1-10000
    pub star_count: i64,
}

impl TransferBusinessAccountStarsParams {
    /// Construct with the required parameters: `business_connection_id`, `star_count`.
    #[must_use]
    pub fn new(business_connection_id: impl Into<String>, star_count: impl Into<i64>) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            star_count: star_count.into(),
        }
    }
}

/// Parameters for Telegram [`transferGift`](https://core.telegram.org/bots/api#transfergift).
///
/// Transfers an owned unique gift to another user. Requires the can_transfer_and_upgrade_gifts
/// business bot right. Requires can_transfer_stars business bot right if the transfer is paid.
/// Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct TransferGiftParams {
    /// Unique identifier of the business connection
    pub business_connection_id: String,
    /// Unique identifier of the regular gift that should be transferred
    pub owned_gift_id: String,
    /// Unique identifier of the chat which will own the gift. The chat must be active in the last 24
    /// hours.
    pub new_owner_chat_id: i64,
    /// The amount of Telegram Stars that will be paid for the transfer from the business account balance.
    /// If positive, then the can_transfer_stars business bot right is required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub star_count: Option<i64>,
}

impl TransferGiftParams {
    /// Construct with the required parameters: `business_connection_id`, `owned_gift_id`, `new_owner_chat_id`.
    #[must_use]
    pub fn new(
        business_connection_id: impl Into<String>,
        owned_gift_id: impl Into<String>,
        new_owner_chat_id: impl Into<i64>,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            owned_gift_id: owned_gift_id.into(),
            new_owner_chat_id: new_owner_chat_id.into(),
            star_count: None,
        }
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn star_count(mut self, value: impl Into<i64>) -> Self {
        self.star_count = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`unbanChatMember`](https://core.telegram.org/bots/api#unbanchatmember).
///
/// Use this method to unban a previously banned user in a supergroup or channel. The user will not
/// return to the group or channel automatically, but will be able to join via link, etc. The bot must
/// be an administrator for this to work. By default, this method guarantees that after the call the
/// user is not a member of the chat, but will be able to join it. So if the user is a member of the
/// chat they will also be removed from the chat. If you don't want this, use the parameter
/// only_if_banned . Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UnbanChatMemberParams {
    /// Unique identifier for the target group or username of the target supergroup or channel in the
    /// format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier of the target user
    pub user_id: i64,
    /// Do nothing if the user is not banned
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_if_banned: Option<bool>,
}

impl UnbanChatMemberParams {
    /// Construct with the required parameters: `chat_id`, `user_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, user_id: impl Into<i64>) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id: user_id.into(),
            only_if_banned: None,
        }
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn only_if_banned(mut self, value: bool) -> Self {
        self.only_if_banned = Some(value);
        self
    }
}

/// Parameters for Telegram [`unbanChatSenderChat`](https://core.telegram.org/bots/api#unbanchatsenderchat).
///
/// Use this method to unban a previously banned channel chat in a supergroup or channel. The bot must
/// be an administrator for this to work and must have the appropriate administrator rights. Returns
/// True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UnbanChatSenderChatParams {
    /// Unique identifier for the target chat or username of the target channel in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier of the target sender chat
    pub sender_chat_id: i64,
}

impl UnbanChatSenderChatParams {
    /// Construct with the required parameters: `chat_id`, `sender_chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>, sender_chat_id: impl Into<i64>) -> Self {
        Self {
            chat_id: chat_id.into(),
            sender_chat_id: sender_chat_id.into(),
        }
    }
}

/// Parameters for Telegram [`unhideGeneralForumTopic`](https://core.telegram.org/bots/api#unhidegeneralforumtopic).
///
/// Use this method to unhide the 'General' topic in a forum supergroup chat. The bot must be an
/// administrator in the chat for this to work and must have the can_manage_topics administrator
/// rights. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UnhideGeneralForumTopicParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
}

impl UnhideGeneralForumTopicParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

/// Parameters for Telegram [`unpinAllChatMessages`](https://core.telegram.org/bots/api#unpinallchatmessages).
///
/// Use this method to clear the list of pinned messages in a chat. In private chats and channel
/// direct messages chats, no additional rights are required to unpin all pinned messages. Conversely,
/// the bot must be an administrator with the 'can_pin_messages' right or the 'can_edit_messages'
/// right to unpin all pinned messages in groups and channels respectively. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UnpinAllChatMessagesParams {
    /// Unique identifier for the target chat or username of the target channel in the format @username
    pub chat_id: crate::chat_id::ChatId,
}

impl UnpinAllChatMessagesParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

/// Parameters for Telegram [`unpinAllForumTopicMessages`](https://core.telegram.org/bots/api#unpinallforumtopicmessages).
///
/// Use this method to clear the list of pinned messages in a forum topic in a forum supergroup chat
/// or a private chat with a user. In the case of a supergroup chat the bot must be an administrator
/// in the chat for this to work and must have the can_pin_messages administrator right in the
/// supergroup. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UnpinAllForumTopicMessagesParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier for the target message thread of the forum topic
    pub message_thread_id: i64,
}

impl UnpinAllForumTopicMessagesParams {
    /// Construct with the required parameters: `chat_id`, `message_thread_id`.
    #[must_use]
    pub fn new(
        chat_id: impl Into<crate::chat_id::ChatId>,
        message_thread_id: impl Into<i64>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id: message_thread_id.into(),
        }
    }
}

/// Parameters for Telegram [`unpinAllGeneralForumTopicMessages`](https://core.telegram.org/bots/api#unpinallgeneralforumtopicmessages).
///
/// Use this method to clear the list of pinned messages in a General forum topic. The bot must be an
/// administrator in the chat for this to work and must have the can_pin_messages administrator right
/// in the supergroup. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UnpinAllGeneralForumTopicMessagesParams {
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    pub chat_id: crate::chat_id::ChatId,
}

impl UnpinAllGeneralForumTopicMessagesParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

/// Parameters for Telegram [`unpinChatMessage`](https://core.telegram.org/bots/api#unpinchatmessage).
///
/// Use this method to remove a message from the list of pinned messages in a chat. In private chats
/// and channel direct messages chats, all messages can be unpinned. Conversely, the bot must be an
/// administrator with the 'can_pin_messages' right or the 'can_edit_messages' right to unpin messages
/// in groups and channels respectively. Returns True on success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UnpinChatMessageParams {
    /// Unique identifier of the business connection on behalf of which the message will be unpinned
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Unique identifier for the target chat or username of the target channel in the format @username
    pub chat_id: crate::chat_id::ChatId,
    /// Identifier of the message to unpin. Required if business_connection_id is specified. If not
    /// specified, the most recent pinned message (by sending date) will be unpinned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<i64>,
}

impl UnpinChatMessageParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_id: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.message_id = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`upgradeGift`](https://core.telegram.org/bots/api#upgradegift).
///
/// Upgrades a given regular gift to a unique gift. Requires the can_transfer_and_upgrade_gifts
/// business bot right. Additionally requires the can_transfer_stars business bot right if the upgrade
/// is paid. Returns True on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct UpgradeGiftParams {
    /// Unique identifier of the business connection
    pub business_connection_id: String,
    /// Unique identifier of the regular gift that should be upgraded to a unique one
    pub owned_gift_id: String,
    /// Pass True to keep the original gift text, sender and receiver in the upgraded gift
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_original_details: Option<bool>,
    /// The amount of Telegram Stars that will be paid for the upgrade from the business account balance.
    /// If gift.prepaid_upgrade_star_count > 0 , then pass 0, otherwise, the can_transfer_stars business
    /// bot right is required and gift.upgrade_star_count must be passed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub star_count: Option<i64>,
}

impl UpgradeGiftParams {
    /// Construct with the required parameters: `business_connection_id`, `owned_gift_id`.
    #[must_use]
    pub fn new(
        business_connection_id: impl Into<String>,
        owned_gift_id: impl Into<String>,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            owned_gift_id: owned_gift_id.into(),
            keep_original_details: None,
            star_count: None,
        }
    }

    /// Sets `Boolean`.
    #[must_use]
    pub fn keep_original_details(mut self, value: bool) -> Self {
        self.keep_original_details = Some(value);
        self
    }

    /// Sets `Integer`.
    #[must_use]
    pub fn star_count(mut self, value: impl Into<i64>) -> Self {
        self.star_count = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`uploadStickerFile`](https://core.telegram.org/bots/api#uploadstickerfile).
///
/// Use this method to upload a file with a sticker for later use in the createNewStickerSet ,
/// addStickerToSet , or replaceStickerInSet methods (the file can be used multiple times). Returns
/// the uploaded File on success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct UploadStickerFileParams {
    /// User identifier of sticker file owner
    pub user_id: i64,
    /// A file with the sticker in .WEBP, .PNG, .TGS, or .WEBM format. See
    /// https://core.telegram.org/stickers for technical requirements. More information on Sending Files »
    pub sticker: crate::input_file::InputFile,
    /// Format of the sticker, must be one of “static”, “animated”, “video”
    pub sticker_format: String,
}

impl UploadStickerFileParams {
    /// Construct with the required parameters: `user_id`, `sticker`, `sticker_format`.
    #[must_use]
    pub fn new(
        user_id: impl Into<i64>,
        sticker: impl Into<crate::input_file::InputFile>,
        sticker_format: impl Into<String>,
    ) -> Self {
        Self {
            user_id: user_id.into(),
            sticker: sticker.into(),
            sticker_format: sticker_format.into(),
        }
    }
}

/// Parameters for Telegram [`verifyChat`](https://core.telegram.org/bots/api#verifychat).
///
/// Verifies a chat on behalf of the organization which is represented by the bot. Returns True on
/// success.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct VerifyChatParams {
    /// Unique identifier for the target chat or username of the target bot, supergroup or channel in the
    /// format @username . Channel direct messages chats can't be verified.
    pub chat_id: crate::chat_id::ChatId,
    /// Custom description for the verification; 0-70 characters. Must be empty if the organization isn't
    /// allowed to provide a custom verification description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_description: Option<String>,
}

impl VerifyChatParams {
    /// Construct with the required parameters: `chat_id`.
    #[must_use]
    pub fn new(chat_id: impl Into<crate::chat_id::ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
            custom_description: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn custom_description(mut self, value: impl Into<String>) -> Self {
        self.custom_description = Some(value.into());
        self
    }
}

/// Parameters for Telegram [`verifyUser`](https://core.telegram.org/bots/api#verifyuser).
///
/// Verifies a user on behalf of the organization which is represented by the bot. Returns True on
/// success.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct VerifyUserParams {
    /// Unique identifier of the target user
    pub user_id: i64,
    /// Custom description for the verification; 0-70 characters. Must be empty if the organization isn't
    /// allowed to provide a custom verification description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_description: Option<String>,
}

impl VerifyUserParams {
    /// Construct with the required parameters: `user_id`.
    #[must_use]
    pub fn new(user_id: impl Into<i64>) -> Self {
        Self {
            user_id: user_id.into(),
            custom_description: None,
        }
    }

    /// Sets `String`.
    #[must_use]
    pub fn custom_description(mut self, value: impl Into<String>) -> Self {
        self.custom_description = Some(value.into());
        self
    }
}

impl Bot {
    /// See [addStickerToSet](https://core.telegram.org/bots/api#addstickertoset). Returns `bool`.
    /// Use this method to add a new sticker to a set created by the bot. Emoji sticker sets can have up
    /// to 200 stickers. Other sticker sets can have up to 120 stickers. Returns True on success.
    pub async fn add_sticker_to_set(
        &self,
        params: &AddStickerToSetParams,
    ) -> Result<bool, crate::Error> {
        self.call("addStickerToSet", params).await
    }

    /// See [answerCallbackQuery](https://core.telegram.org/bots/api#answercallbackquery). Returns `bool`.
    /// Use this method to send answers to callback queries sent from inline keyboards . The answer will
    /// be displayed to the user as a notification at the top of the chat screen or as an alert. On
    /// success, True is returned.
    pub async fn answer_callback_query(
        &self,
        params: &AnswerCallbackQueryParams,
    ) -> Result<bool, crate::Error> {
        self.call("answerCallbackQuery", params).await
    }

    /// See [answerChatJoinRequestQuery](https://core.telegram.org/bots/api#answerchatjoinrequestquery). Returns `bool`.
    /// Use this method to process a received chat join request query. Returns True on success.
    pub async fn answer_chat_join_request_query(
        &self,
        params: &AnswerChatJoinRequestQueryParams,
    ) -> Result<bool, crate::Error> {
        self.call("answerChatJoinRequestQuery", params).await
    }

    /// See [answerGuestQuery](https://core.telegram.org/bots/api#answerguestquery). Returns `SentGuestMessage`.
    /// Use this method to reply to a received guest message. On success, a SentGuestMessage object is
    /// returned.
    pub async fn answer_guest_query(
        &self,
        params: &AnswerGuestQueryParams,
    ) -> Result<SentGuestMessage, crate::Error> {
        self.call("answerGuestQuery", params).await
    }

    /// See [answerInlineQuery](https://core.telegram.org/bots/api#answerinlinequery). Returns `bool`.
    /// Use this method to send answers to an inline query. On success, True is returned. No more than 50
    /// results per query are allowed.
    pub async fn answer_inline_query(
        &self,
        params: &AnswerInlineQueryParams,
    ) -> Result<bool, crate::Error> {
        self.call("answerInlineQuery", params).await
    }

    /// See [answerPreCheckoutQuery](https://core.telegram.org/bots/api#answerprecheckoutquery). Returns `bool`.
    /// Once the user has confirmed their payment and shipping details, the Bot API sends the final
    /// confirmation in the form of an Update with the field pre_checkout_query . Use this method to
    /// respond to such pre-checkout queries. On success, True is returned. Note: The Bot API must receive
    /// an answer within 10 seconds after the pre-checkout query was sent.
    pub async fn answer_pre_checkout_query(
        &self,
        params: &AnswerPreCheckoutQueryParams,
    ) -> Result<bool, crate::Error> {
        self.call("answerPreCheckoutQuery", params).await
    }

    /// See [answerShippingQuery](https://core.telegram.org/bots/api#answershippingquery). Returns `bool`.
    /// If you sent an invoice requesting a shipping address and the parameter is_flexible was specified,
    /// the Bot API will send an Update with a shipping_query field to the bot. Use this method to reply
    /// to shipping queries. On success, True is returned.
    pub async fn answer_shipping_query(
        &self,
        params: &AnswerShippingQueryParams,
    ) -> Result<bool, crate::Error> {
        self.call("answerShippingQuery", params).await
    }

    /// See [answerWebAppQuery](https://core.telegram.org/bots/api#answerwebappquery). Returns `SentWebAppMessage`.
    /// Use this method to set the result of an interaction with a Web App and send a corresponding
    /// message on behalf of the user to the chat from which the query originated. On success, a
    /// SentWebAppMessage object is returned.
    pub async fn answer_web_app_query(
        &self,
        params: &AnswerWebAppQueryParams,
    ) -> Result<SentWebAppMessage, crate::Error> {
        self.call("answerWebAppQuery", params).await
    }

    /// See [approveChatJoinRequest](https://core.telegram.org/bots/api#approvechatjoinrequest). Returns `bool`.
    /// Use this method to approve a chat join request. The bot must be an administrator in the chat for
    /// this to work and must have the can_invite_users administrator right. Returns True on success.
    pub async fn approve_chat_join_request(
        &self,
        params: &ApproveChatJoinRequestParams,
    ) -> Result<bool, crate::Error> {
        self.call("approveChatJoinRequest", params).await
    }

    /// See [approveSuggestedPost](https://core.telegram.org/bots/api#approvesuggestedpost). Returns `bool`.
    /// Use this method to approve a suggested post in a direct messages chat. The bot must have the
    /// 'can_post_messages' administrator right in the corresponding channel chat. Returns True on
    /// success.
    pub async fn approve_suggested_post(
        &self,
        params: &ApproveSuggestedPostParams,
    ) -> Result<bool, crate::Error> {
        self.call("approveSuggestedPost", params).await
    }

    /// See [banChatMember](https://core.telegram.org/bots/api#banchatmember). Returns `bool`.
    /// Use this method to ban a user in a group, a supergroup or a channel. In the case of supergroups
    /// and channels, the user will not be able to return to the chat on their own using invite links,
    /// etc., unless unbanned first. The bot must be an administrator in the chat for this to work and
    /// must have the appropriate administrator rights. Returns True on success.
    pub async fn ban_chat_member(
        &self,
        params: &BanChatMemberParams,
    ) -> Result<bool, crate::Error> {
        self.call("banChatMember", params).await
    }

    /// See [banChatSenderChat](https://core.telegram.org/bots/api#banchatsenderchat). Returns `bool`.
    /// Use this method to ban a channel chat in a supergroup or a channel. Until the chat is unbanned ,
    /// the owner of the banned chat won't be able to send messages on behalf of any of their channels .
    /// The bot must be an administrator in the supergroup or channel for this to work and must have the
    /// appropriate administrator rights. Returns True on success.
    pub async fn ban_chat_sender_chat(
        &self,
        params: &BanChatSenderChatParams,
    ) -> Result<bool, crate::Error> {
        self.call("banChatSenderChat", params).await
    }

    /// See [close](https://core.telegram.org/bots/api#close). Returns `bool`.
    /// Use this method to close the bot instance before moving it from one local server to another. You
    /// need to delete the webhook before calling this method to ensure that the bot isn't launched again
    /// after server restart. The method will return error 429 in the first 10 minutes after the bot is
    /// launched. Returns True on success. Requires no parameters.
    pub async fn close(&self, params: &CloseParams) -> Result<bool, crate::Error> {
        self.call("close", params).await
    }

    /// See [closeForumTopic](https://core.telegram.org/bots/api#closeforumtopic). Returns `bool`.
    /// Use this method to close an open topic in a forum supergroup chat. The bot must be an
    /// administrator in the chat for this to work and must have the can_manage_topics administrator
    /// rights, unless it is the creator of the topic. Returns True on success.
    pub async fn close_forum_topic(
        &self,
        params: &CloseForumTopicParams,
    ) -> Result<bool, crate::Error> {
        self.call("closeForumTopic", params).await
    }

    /// See [closeGeneralForumTopic](https://core.telegram.org/bots/api#closegeneralforumtopic). Returns `bool`.
    /// Use this method to close an open 'General' topic in a forum supergroup chat. The bot must be an
    /// administrator in the chat for this to work and must have the can_manage_topics administrator
    /// rights. Returns True on success.
    pub async fn close_general_forum_topic(
        &self,
        params: &CloseGeneralForumTopicParams,
    ) -> Result<bool, crate::Error> {
        self.call("closeGeneralForumTopic", params).await
    }

    /// See [convertGiftToStars](https://core.telegram.org/bots/api#convertgifttostars). Returns `bool`.
    /// Converts a given regular gift to Telegram Stars. Requires the can_convert_gifts_to_stars business
    /// bot right. Returns True on success.
    pub async fn convert_gift_to_stars(
        &self,
        params: &ConvertGiftToStarsParams,
    ) -> Result<bool, crate::Error> {
        self.call("convertGiftToStars", params).await
    }

    /// See [copyMessage](https://core.telegram.org/bots/api#copymessage). Returns `MessageId`.
    /// Use this method to copy messages of any kind. Service messages, paid media messages, giveaway
    /// messages, giveaway winners messages, and invoice messages can't be copied. A quiz poll can be
    /// copied only if the value of the field correct_option_ids is known to the bot. The method is
    /// analogous to the method forwardMessage , but the copied message doesn't have a link to the
    /// original message. Returns the MessageId of the sent message on success.
    pub async fn copy_message(
        &self,
        params: &CopyMessageParams,
    ) -> Result<MessageId, crate::Error> {
        self.call("copyMessage", params).await
    }

    /// See [copyMessages](https://core.telegram.org/bots/api#copymessages). Returns `Vec<MessageId>`.
    /// Use this method to copy messages of any kind. If some of the specified messages can't be found or
    /// copied, they are skipped. Service messages, paid media messages, giveaway messages, giveaway
    /// winners messages, and invoice messages can't be copied. A quiz poll can be copied only if the
    /// value of the field correct_option_ids is known to the bot. The method is analogous to the method
    /// forwardMessages , but the copied messages don't have a link to the original message. Album
    /// grouping is kept for copied messages. On success, an Array of MessageId of the sent messages is
    /// returned.
    pub async fn copy_messages(
        &self,
        params: &CopyMessagesParams,
    ) -> Result<Vec<MessageId>, crate::Error> {
        self.call("copyMessages", params).await
    }

    /// See [createChatInviteLink](https://core.telegram.org/bots/api#createchatinvitelink). Returns `ChatInviteLink`.
    /// Use this method to create an additional invite link for a chat. The bot must be an administrator
    /// in the chat for this to work and must have the appropriate administrator rights. The link can be
    /// revoked using the method revokeChatInviteLink . Returns the new invite link as ChatInviteLink
    /// object.
    pub async fn create_chat_invite_link(
        &self,
        params: &CreateChatInviteLinkParams,
    ) -> Result<ChatInviteLink, crate::Error> {
        self.call("createChatInviteLink", params).await
    }

    /// See [createChatSubscriptionInviteLink](https://core.telegram.org/bots/api#createchatsubscriptioninvitelink). Returns `ChatInviteLink`.
    /// Use this method to create a subscription invite link for a channel chat. The bot must have the
    /// can_invite_users administrator rights. The link can be edited using the method
    /// editChatSubscriptionInviteLink or revoked using the method revokeChatInviteLink . Returns the new
    /// invite link as a ChatInviteLink object.
    pub async fn create_chat_subscription_invite_link(
        &self,
        params: &CreateChatSubscriptionInviteLinkParams,
    ) -> Result<ChatInviteLink, crate::Error> {
        self.call("createChatSubscriptionInviteLink", params).await
    }

    /// See [createForumTopic](https://core.telegram.org/bots/api#createforumtopic). Returns `ForumTopic`.
    /// Use this method to create a topic in a forum supergroup chat or a private chat with a user. In the
    /// case of a supergroup chat the bot must be an administrator in the chat for this to work and must
    /// have the can_manage_topics administrator right. Returns information about the created topic as a
    /// ForumTopic object.
    pub async fn create_forum_topic(
        &self,
        params: &CreateForumTopicParams,
    ) -> Result<ForumTopic, crate::Error> {
        self.call("createForumTopic", params).await
    }

    /// See [createInvoiceLink](https://core.telegram.org/bots/api#createinvoicelink). Returns `String`.
    /// Use this method to create a link for an invoice. Returns the created invoice link as String on
    /// success.
    pub async fn create_invoice_link(
        &self,
        params: &CreateInvoiceLinkParams,
    ) -> Result<String, crate::Error> {
        self.call("createInvoiceLink", params).await
    }

    /// See [createNewStickerSet](https://core.telegram.org/bots/api#createnewstickerset). Returns `bool`.
    /// Use this method to create a new sticker set owned by a user. The bot will be able to edit the
    /// sticker set thus created. Returns True on success.
    pub async fn create_new_sticker_set(
        &self,
        params: &CreateNewStickerSetParams,
    ) -> Result<bool, crate::Error> {
        self.call("createNewStickerSet", params).await
    }

    /// See [declineChatJoinRequest](https://core.telegram.org/bots/api#declinechatjoinrequest). Returns `bool`.
    /// Use this method to decline a chat join request. The bot must be an administrator in the chat for
    /// this to work and must have the can_invite_users administrator right. Returns True on success.
    pub async fn decline_chat_join_request(
        &self,
        params: &DeclineChatJoinRequestParams,
    ) -> Result<bool, crate::Error> {
        self.call("declineChatJoinRequest", params).await
    }

    /// See [declineSuggestedPost](https://core.telegram.org/bots/api#declinesuggestedpost). Returns `bool`.
    /// Use this method to decline a suggested post in a direct messages chat. The bot must have the
    /// 'can_manage_direct_messages' administrator right in the corresponding channel chat. Returns True
    /// on success.
    pub async fn decline_suggested_post(
        &self,
        params: &DeclineSuggestedPostParams,
    ) -> Result<bool, crate::Error> {
        self.call("declineSuggestedPost", params).await
    }

    /// See [deleteAllMessageReactions](https://core.telegram.org/bots/api#deleteallmessagereactions). Returns `bool`.
    /// Use this method to remove up to 10000 recent reactions in a group or a supergroup chat added by a
    /// given user or chat. The bot must have the 'can_delete_messages' administrator right in the chat.
    /// Returns True on success.
    pub async fn delete_all_message_reactions(
        &self,
        params: &DeleteAllMessageReactionsParams,
    ) -> Result<bool, crate::Error> {
        self.call("deleteAllMessageReactions", params).await
    }

    /// See [deleteBusinessMessages](https://core.telegram.org/bots/api#deletebusinessmessages). Returns `bool`.
    /// Delete messages on behalf of a business account. Requires the can_delete_sent_messages business
    /// bot right to delete messages sent by the bot itself, or the can_delete_all_messages business bot
    /// right to delete any message. Returns True on success.
    pub async fn delete_business_messages(
        &self,
        params: &DeleteBusinessMessagesParams,
    ) -> Result<bool, crate::Error> {
        self.call("deleteBusinessMessages", params).await
    }

    /// See [deleteChatPhoto](https://core.telegram.org/bots/api#deletechatphoto). Returns `bool`.
    /// Use this method to delete a chat photo. Photos can't be changed for private chats. The bot must be
    /// an administrator in the chat for this to work and must have the appropriate administrator rights.
    /// Returns True on success.
    pub async fn delete_chat_photo(
        &self,
        params: &DeleteChatPhotoParams,
    ) -> Result<bool, crate::Error> {
        self.call("deleteChatPhoto", params).await
    }

    /// See [deleteChatStickerSet](https://core.telegram.org/bots/api#deletechatstickerset). Returns `bool`.
    /// Use this method to delete a group sticker set from a supergroup. The bot must be an administrator
    /// in the chat for this to work and must have the appropriate administrator rights. Use the field
    /// can_set_sticker_set optionally returned in getChat requests to check if the bot can use this
    /// method. Returns True on success.
    pub async fn delete_chat_sticker_set(
        &self,
        params: &DeleteChatStickerSetParams,
    ) -> Result<bool, crate::Error> {
        self.call("deleteChatStickerSet", params).await
    }

    /// See [deleteEphemeralMessage](https://core.telegram.org/bots/api#deleteephemeralmessage). Returns `bool`.
    /// Use this method to delete an ephemeral message. Note that it is not guaranteed that the user will
    /// receive the message deletion event, especially if they are offline. Returns True on success.
    pub async fn delete_ephemeral_message(
        &self,
        params: &DeleteEphemeralMessageParams,
    ) -> Result<bool, crate::Error> {
        self.call("deleteEphemeralMessage", params).await
    }

    /// See [deleteForumTopic](https://core.telegram.org/bots/api#deleteforumtopic). Returns `bool`.
    /// Use this method to delete a forum topic along with all its messages in a forum supergroup chat or
    /// a private chat with a user. In the case of a supergroup chat the bot must be an administrator in
    /// the chat for this to work and must have the can_delete_messages administrator rights. Returns True
    /// on success.
    pub async fn delete_forum_topic(
        &self,
        params: &DeleteForumTopicParams,
    ) -> Result<bool, crate::Error> {
        self.call("deleteForumTopic", params).await
    }

    /// See [deleteMessage](https://core.telegram.org/bots/api#deletemessage). Returns `bool`.
    /// Use this method to delete a message, including service messages, with the following limitations: -
    /// A message can only be deleted if it was sent less than 48 hours ago. - Service messages about a
    /// supergroup, channel, or forum topic creation can't be deleted. - A dice message in a private chat
    /// can only be deleted if it was sent more than 24 hours ago. - Bots can delete outgoing messages in
    /// private chats, groups, and supergroups. - Bots can delete incoming messages in private chats. -
    /// Bots granted can_post_messages permissions can delete outgoing messages in channels. - If the bot
    /// is an administrator of a group, it can delete any message there. - If the bot has
    /// can_delete_messages administrator right in a supergroup or a channel, it can delete any message
    /// there. - If the bot has can_manage_direct_messages administrator right in a channel, it can delete
    /// any message in the corresponding direct messages chat. Returns True on success.
    pub async fn delete_message(&self, params: &DeleteMessageParams) -> Result<bool, crate::Error> {
        self.call("deleteMessage", params).await
    }

    /// See [deleteMessageReaction](https://core.telegram.org/bots/api#deletemessagereaction). Returns `bool`.
    /// Use this method to remove a reaction from a message in a group or a supergroup chat. The bot must
    /// have the 'can_delete_messages' administrator right in the chat. Returns True on success.
    pub async fn delete_message_reaction(
        &self,
        params: &DeleteMessageReactionParams,
    ) -> Result<bool, crate::Error> {
        self.call("deleteMessageReaction", params).await
    }

    /// See [deleteMessages](https://core.telegram.org/bots/api#deletemessages). Returns `bool`.
    /// Use this method to delete multiple messages simultaneously. If some of the specified messages
    /// can't be found, they are skipped. Returns True on success.
    pub async fn delete_messages(
        &self,
        params: &DeleteMessagesParams,
    ) -> Result<bool, crate::Error> {
        self.call("deleteMessages", params).await
    }

    /// See [deleteMyCommands](https://core.telegram.org/bots/api#deletemycommands). Returns `bool`.
    /// Use this method to delete the list of the bot's commands for the given scope and user language.
    /// After deletion, higher level commands will be shown to affected users. Returns True on success.
    pub async fn delete_my_commands(
        &self,
        params: &DeleteMyCommandsParams,
    ) -> Result<bool, crate::Error> {
        self.call("deleteMyCommands", params).await
    }

    /// See [deleteStickerFromSet](https://core.telegram.org/bots/api#deletestickerfromset). Returns `bool`.
    /// Use this method to delete a sticker from a set created by the bot. Returns True on success.
    pub async fn delete_sticker_from_set(
        &self,
        params: &DeleteStickerFromSetParams,
    ) -> Result<bool, crate::Error> {
        self.call("deleteStickerFromSet", params).await
    }

    /// See [deleteStickerSet](https://core.telegram.org/bots/api#deletestickerset). Returns `bool`.
    /// Use this method to delete a sticker set that was created by the bot. Returns True on success.
    pub async fn delete_sticker_set(
        &self,
        params: &DeleteStickerSetParams,
    ) -> Result<bool, crate::Error> {
        self.call("deleteStickerSet", params).await
    }

    /// See [deleteStory](https://core.telegram.org/bots/api#deletestory). Returns `bool`.
    /// Deletes a story previously posted by the bot on behalf of a managed business account. Requires the
    /// can_manage_stories business bot right. Returns True on success.
    pub async fn delete_story(&self, params: &DeleteStoryParams) -> Result<bool, crate::Error> {
        self.call("deleteStory", params).await
    }

    /// See [deleteWebhook](https://core.telegram.org/bots/api#deletewebhook). Returns `bool`.
    /// Use this method to remove webhook integration if you decide to switch back to getUpdates . Returns
    /// True on success.
    pub async fn delete_webhook(&self, params: &DeleteWebhookParams) -> Result<bool, crate::Error> {
        self.call("deleteWebhook", params).await
    }

    /// See [editChatInviteLink](https://core.telegram.org/bots/api#editchatinvitelink). Returns `ChatInviteLink`.
    /// Use this method to edit a non-primary invite link created by the bot. The bot must be an
    /// administrator in the chat for this to work and must have the appropriate administrator rights.
    /// Returns the edited invite link as a ChatInviteLink object.
    pub async fn edit_chat_invite_link(
        &self,
        params: &EditChatInviteLinkParams,
    ) -> Result<ChatInviteLink, crate::Error> {
        self.call("editChatInviteLink", params).await
    }

    /// See [editChatSubscriptionInviteLink](https://core.telegram.org/bots/api#editchatsubscriptioninvitelink). Returns `ChatInviteLink`.
    /// Use this method to edit a subscription invite link created by the bot. The bot must have the
    /// can_invite_users administrator rights. Returns the edited invite link as a ChatInviteLink object.
    pub async fn edit_chat_subscription_invite_link(
        &self,
        params: &EditChatSubscriptionInviteLinkParams,
    ) -> Result<ChatInviteLink, crate::Error> {
        self.call("editChatSubscriptionInviteLink", params).await
    }

    /// See [editEphemeralMessageCaption](https://core.telegram.org/bots/api#editephemeralmessagecaption). Returns `bool`.
    /// Use this method to edit the caption of an ephemeral message. Note that it is not guaranteed that
    /// the user will receive the message edit event, especially if they are offline. On success, True is
    /// returned.
    pub async fn edit_ephemeral_message_caption(
        &self,
        params: &EditEphemeralMessageCaptionParams,
    ) -> Result<bool, crate::Error> {
        self.call("editEphemeralMessageCaption", params).await
    }

    /// See [editEphemeralMessageMedia](https://core.telegram.org/bots/api#editephemeralmessagemedia). Returns `bool`.
    /// Use this method to edit the media of an ephemeral message. Note that it is not guaranteed that the
    /// user will receive the message edit event, especially if they are offline. On success, True is
    /// returned.
    pub async fn edit_ephemeral_message_media(
        &self,
        params: &EditEphemeralMessageMediaParams,
    ) -> Result<bool, crate::Error> {
        self.call("editEphemeralMessageMedia", params).await
    }

    /// See [editEphemeralMessageReplyMarkup](https://core.telegram.org/bots/api#editephemeralmessagereplymarkup). Returns `bool`.
    /// Use this method to edit only the reply markup of an ephemeral message. Note that it is not
    /// guaranteed that the user will receive the message edit event, especially if they are offline. On
    /// success, True is returned.
    pub async fn edit_ephemeral_message_reply_markup(
        &self,
        params: &EditEphemeralMessageReplyMarkupParams,
    ) -> Result<bool, crate::Error> {
        self.call("editEphemeralMessageReplyMarkup", params).await
    }

    /// See [editEphemeralMessageText](https://core.telegram.org/bots/api#editephemeralmessagetext). Returns `bool`.
    /// Use this method to edit an ephemeral text or rich message. Note that it is not guaranteed that the
    /// user will receive the message edit event, especially if they are offline. On success, True is
    /// returned.
    pub async fn edit_ephemeral_message_text(
        &self,
        params: &EditEphemeralMessageTextParams,
    ) -> Result<bool, crate::Error> {
        self.call("editEphemeralMessageText", params).await
    }

    /// See [editForumTopic](https://core.telegram.org/bots/api#editforumtopic). Returns `bool`.
    /// Use this method to edit name and icon of a topic in a forum supergroup chat or a private chat with
    /// a user. In the case of a supergroup chat the bot must be an administrator in the chat for this to
    /// work and must have the can_manage_topics administrator rights, unless it is the creator of the
    /// topic. Returns True on success.
    pub async fn edit_forum_topic(
        &self,
        params: &EditForumTopicParams,
    ) -> Result<bool, crate::Error> {
        self.call("editForumTopic", params).await
    }

    /// See [editGeneralForumTopic](https://core.telegram.org/bots/api#editgeneralforumtopic). Returns `bool`.
    /// Use this method to edit the name of the 'General' topic in a forum supergroup chat. The bot must
    /// be an administrator in the chat for this to work and must have the can_manage_topics administrator
    /// rights. Returns True on success.
    pub async fn edit_general_forum_topic(
        &self,
        params: &EditGeneralForumTopicParams,
    ) -> Result<bool, crate::Error> {
        self.call("editGeneralForumTopic", params).await
    }

    /// See [editMessageCaption](https://core.telegram.org/bots/api#editmessagecaption). Returns `MessageOrBool`.
    /// Use this method to edit captions of messages. On success, if the edited message is not an inline
    /// message, the edited Message is returned, otherwise True is returned. Note that business messages
    /// that were not sent by the bot and do not contain an inline keyboard can only be edited within 48
    /// hours from the time they were sent.
    pub async fn edit_message_caption(
        &self,
        params: &EditMessageCaptionParams,
    ) -> Result<MessageOrBool, crate::Error> {
        self.call("editMessageCaption", params).await
    }

    /// See [editMessageChecklist](https://core.telegram.org/bots/api#editmessagechecklist). Returns `Message`.
    /// Use this method to edit a checklist on behalf of a connected business account. On success, the
    /// edited Message is returned.
    pub async fn edit_message_checklist(
        &self,
        params: &EditMessageChecklistParams,
    ) -> Result<Message, crate::Error> {
        self.call("editMessageChecklist", params).await
    }

    /// See [editMessageLiveLocation](https://core.telegram.org/bots/api#editmessagelivelocation). Returns `MessageOrBool`.
    /// Use this method to edit live location messages. A location can be edited until its live_period
    /// expires or editing is explicitly disabled by a call to stopMessageLiveLocation . On success, if
    /// the edited message is not an inline message, the edited Message is returned, otherwise True is
    /// returned.
    pub async fn edit_message_live_location(
        &self,
        params: &EditMessageLiveLocationParams,
    ) -> Result<MessageOrBool, crate::Error> {
        self.call("editMessageLiveLocation", params).await
    }

    /// See [editMessageMedia](https://core.telegram.org/bots/api#editmessagemedia). Returns `MessageOrBool`.
    /// Use this method to edit animation, audio, document, live photo, photo, or video messages, or to
    /// replace a text or a rich message with a media. If a message is part of a message album, then it
    /// can be edited only to an audio for audio albums, only to a document for document albums and to a
    /// photo, a live photo, or a video otherwise. When an inline message is edited, a new file can't be
    /// uploaded; use a previously uploaded file via its file_id or specify a URL. On success, if the
    /// edited message is not an inline message, the edited Message is returned, otherwise True is
    /// returned. Note that business messages that were not sent by the bot and do not contain an inline
    /// keyboard can only be edited within 48 hours from the time they were sent.
    pub async fn edit_message_media(
        &self,
        params: &EditMessageMediaParams,
    ) -> Result<MessageOrBool, crate::Error> {
        self.call("editMessageMedia", params).await
    }

    /// See [editMessageReplyMarkup](https://core.telegram.org/bots/api#editmessagereplymarkup). Returns `MessageOrBool`.
    /// Use this method to edit only the reply markup of messages. On success, if the edited message is
    /// not an inline message, the edited Message is returned, otherwise True is returned. Note that
    /// business messages that were not sent by the bot and do not contain an inline keyboard can only be
    /// edited within 48 hours from the time they were sent.
    pub async fn edit_message_reply_markup(
        &self,
        params: &EditMessageReplyMarkupParams,
    ) -> Result<MessageOrBool, crate::Error> {
        self.call("editMessageReplyMarkup", params).await
    }

    /// See [editMessageText](https://core.telegram.org/bots/api#editmessagetext). Returns `MessageOrBool`.
    /// Use this method to edit text, rich and game messages. On success, if the edited message is not an
    /// inline message, the edited Message is returned, otherwise True is returned. Note that business
    /// messages that were not sent by the bot and do not contain an inline keyboard can only be edited
    /// within 48 hours from the time they were sent.
    pub async fn edit_message_text(
        &self,
        params: &EditMessageTextParams,
    ) -> Result<MessageOrBool, crate::Error> {
        self.call("editMessageText", params).await
    }

    /// See [editStory](https://core.telegram.org/bots/api#editstory). Returns `Story`.
    /// Edits a story previously posted by the bot on behalf of a managed business account. Requires the
    /// can_manage_stories business bot right. Returns Story on success.
    pub async fn edit_story(&self, params: &EditStoryParams) -> Result<Story, crate::Error> {
        self.call("editStory", params).await
    }

    /// See [editUserStarSubscription](https://core.telegram.org/bots/api#edituserstarsubscription). Returns `bool`.
    /// Allows the bot to cancel or re-enable extension of a subscription paid in Telegram Stars. Returns
    /// True on success.
    pub async fn edit_user_star_subscription(
        &self,
        params: &EditUserStarSubscriptionParams,
    ) -> Result<bool, crate::Error> {
        self.call("editUserStarSubscription", params).await
    }

    /// See [exportChatInviteLink](https://core.telegram.org/bots/api#exportchatinvitelink). Returns `String`.
    /// Use this method to generate a new primary invite link for a chat; any previously generated primary
    /// link is revoked. The bot must be an administrator in the chat for this to work and must have the
    /// appropriate administrator rights. Returns the new invite link as String on success.
    pub async fn export_chat_invite_link(
        &self,
        params: &ExportChatInviteLinkParams,
    ) -> Result<String, crate::Error> {
        self.call("exportChatInviteLink", params).await
    }

    /// See [forwardMessage](https://core.telegram.org/bots/api#forwardmessage). Returns `Message`.
    /// Use this method to forward messages of any kind. Service messages and messages with protected
    /// content can't be forwarded. On success, the sent Message is returned.
    pub async fn forward_message(
        &self,
        params: &ForwardMessageParams,
    ) -> Result<Message, crate::Error> {
        self.call("forwardMessage", params).await
    }

    /// See [forwardMessages](https://core.telegram.org/bots/api#forwardmessages). Returns `Vec<MessageId>`.
    /// Use this method to forward multiple messages of any kind. If some of the specified messages can't
    /// be found or forwarded, they are skipped. Service messages and messages with protected content
    /// can't be forwarded. Album grouping is kept for forwarded messages. On success, an Array of
    /// MessageId of the sent messages is returned.
    pub async fn forward_messages(
        &self,
        params: &ForwardMessagesParams,
    ) -> Result<Vec<MessageId>, crate::Error> {
        self.call("forwardMessages", params).await
    }

    /// See [getAvailableGifts](https://core.telegram.org/bots/api#getavailablegifts). Returns `Gifts`.
    /// Returns the list of gifts that can be sent by the bot to users and channel chats. Requires no
    /// parameters. Returns a Gifts object.
    pub async fn get_available_gifts(
        &self,
        params: &GetAvailableGiftsParams,
    ) -> Result<Gifts, crate::Error> {
        self.call("getAvailableGifts", params).await
    }

    /// See [getBusinessAccountGifts](https://core.telegram.org/bots/api#getbusinessaccountgifts). Returns `OwnedGifts`.
    /// Returns the gifts received and owned by a managed business account. Requires the
    /// can_view_gifts_and_stars business bot right. Returns OwnedGifts on success.
    pub async fn get_business_account_gifts(
        &self,
        params: &GetBusinessAccountGiftsParams,
    ) -> Result<OwnedGifts, crate::Error> {
        self.call("getBusinessAccountGifts", params).await
    }

    /// See [getBusinessAccountStarBalance](https://core.telegram.org/bots/api#getbusinessaccountstarbalance). Returns `StarAmount`.
    /// Returns the amount of Telegram Stars owned by a managed business account. Requires the
    /// can_view_gifts_and_stars business bot right. Returns StarAmount on success.
    pub async fn get_business_account_star_balance(
        &self,
        params: &GetBusinessAccountStarBalanceParams,
    ) -> Result<StarAmount, crate::Error> {
        self.call("getBusinessAccountStarBalance", params).await
    }

    /// See [getBusinessConnection](https://core.telegram.org/bots/api#getbusinessconnection). Returns `BusinessConnection`.
    /// Use this method to get information about the connection of the bot with a business account.
    /// Returns a BusinessConnection object on success.
    pub async fn get_business_connection(
        &self,
        params: &GetBusinessConnectionParams,
    ) -> Result<BusinessConnection, crate::Error> {
        self.call("getBusinessConnection", params).await
    }

    /// See [getChat](https://core.telegram.org/bots/api#getchat). Returns `ChatFullInfo`.
    /// Use this method to get up-to-date information about the chat. Returns a ChatFullInfo object on
    /// success.
    pub async fn get_chat(&self, params: &GetChatParams) -> Result<ChatFullInfo, crate::Error> {
        self.call("getChat", params).await
    }

    /// See [getChatAdministrators](https://core.telegram.org/bots/api#getchatadministrators). Returns `Vec<ChatMember>`.
    /// Use this method to get a list of administrators in a chat. Returns an Array of ChatMember objects.
    pub async fn get_chat_administrators(
        &self,
        params: &GetChatAdministratorsParams,
    ) -> Result<Vec<ChatMember>, crate::Error> {
        self.call("getChatAdministrators", params).await
    }

    /// See [getChatGifts](https://core.telegram.org/bots/api#getchatgifts). Returns `OwnedGifts`.
    /// Returns the gifts owned by a chat. Returns OwnedGifts on success.
    pub async fn get_chat_gifts(
        &self,
        params: &GetChatGiftsParams,
    ) -> Result<OwnedGifts, crate::Error> {
        self.call("getChatGifts", params).await
    }

    /// See [getChatMember](https://core.telegram.org/bots/api#getchatmember). Returns `ChatMember`.
    /// Use this method to get information about a member of a chat. The method is only guaranteed to work
    /// for other users if the bot is an administrator in the chat. Returns a ChatMember object on
    /// success.
    pub async fn get_chat_member(
        &self,
        params: &GetChatMemberParams,
    ) -> Result<ChatMember, crate::Error> {
        self.call("getChatMember", params).await
    }

    /// See [getChatMemberCount](https://core.telegram.org/bots/api#getchatmembercount). Returns `i64`.
    /// Use this method to get the number of members in a chat. Returns Integer on success.
    pub async fn get_chat_member_count(
        &self,
        params: &GetChatMemberCountParams,
    ) -> Result<i64, crate::Error> {
        self.call("getChatMemberCount", params).await
    }

    /// See [getChatMenuButton](https://core.telegram.org/bots/api#getchatmenubutton). Returns `MenuButton`.
    /// Use this method to get the current value of the bot's menu button in a private chat, or the
    /// default menu button. Returns MenuButton on success.
    pub async fn get_chat_menu_button(
        &self,
        params: &GetChatMenuButtonParams,
    ) -> Result<MenuButton, crate::Error> {
        self.call("getChatMenuButton", params).await
    }

    /// See [getCustomEmojiStickers](https://core.telegram.org/bots/api#getcustomemojistickers). Returns `Vec<Sticker>`.
    /// Use this method to get information about custom emoji stickers by their identifiers. Returns an
    /// Array of Sticker objects.
    pub async fn get_custom_emoji_stickers(
        &self,
        params: &GetCustomEmojiStickersParams,
    ) -> Result<Vec<Sticker>, crate::Error> {
        self.call("getCustomEmojiStickers", params).await
    }

    /// See [getFile](https://core.telegram.org/bots/api#getfile). Returns `File`.
    /// Use this method to get basic information about a file and prepare it for downloading. For the
    /// moment, bots can download files of up to 20MB in size. On success, a File object is returned. The
    /// file can then be downloaded via the link https://api.telegram.org/file/bot<token>/<file_path> ,
    /// where <file_path> is taken from the response. It is guaranteed that the link will be valid for at
    /// least 1 hour. When the link expires, a new one can be requested by calling getFile again.
    pub async fn get_file(&self, params: &GetFileParams) -> Result<File, crate::Error> {
        self.call("getFile", params).await
    }

    /// See [getForumTopicIconStickers](https://core.telegram.org/bots/api#getforumtopiciconstickers). Returns `Vec<Sticker>`.
    /// Use this method to get custom emoji stickers, which can be used as a forum topic icon by any user.
    /// Requires no parameters. Returns an Array of Sticker objects.
    pub async fn get_forum_topic_icon_stickers(
        &self,
        params: &GetForumTopicIconStickersParams,
    ) -> Result<Vec<Sticker>, crate::Error> {
        self.call("getForumTopicIconStickers", params).await
    }

    /// See [getGameHighScores](https://core.telegram.org/bots/api#getgamehighscores). Returns `Vec<GameHighScore>`.
    /// Use this method to get data for high score tables. Will return the score of the specified user and
    /// several of their neighbors in a game. Returns an Array of GameHighScore objects.
    pub async fn get_game_high_scores(
        &self,
        params: &GetGameHighScoresParams,
    ) -> Result<Vec<GameHighScore>, crate::Error> {
        self.call("getGameHighScores", params).await
    }

    /// See [getManagedBotAccessSettings](https://core.telegram.org/bots/api#getmanagedbotaccesssettings). Returns `BotAccessSettings`.
    /// Use this method to get the access settings of a managed bot. Returns a BotAccessSettings object on
    /// success.
    pub async fn get_managed_bot_access_settings(
        &self,
        params: &GetManagedBotAccessSettingsParams,
    ) -> Result<BotAccessSettings, crate::Error> {
        self.call("getManagedBotAccessSettings", params).await
    }

    /// See [getManagedBotToken](https://core.telegram.org/bots/api#getmanagedbottoken). Returns `String`.
    /// Use this method to get the token of a managed bot. Returns the token as String on success.
    pub async fn get_managed_bot_token(
        &self,
        params: &GetManagedBotTokenParams,
    ) -> Result<String, crate::Error> {
        self.call("getManagedBotToken", params).await
    }

    /// See [getMe](https://core.telegram.org/bots/api#getme). Returns `User`.
    /// A simple method for testing your bot's authentication token. Requires no parameters. Returns basic
    /// information about the bot in form of a User object.
    pub async fn get_me(&self, params: &GetMeParams) -> Result<User, crate::Error> {
        self.call("getMe", params).await
    }

    /// See [getMyCommands](https://core.telegram.org/bots/api#getmycommands). Returns `Vec<BotCommand>`.
    /// Use this method to get the current list of the bot's commands for the given scope and user
    /// language. Returns an Array of BotCommand objects. If commands aren't set, an empty list is
    /// returned.
    pub async fn get_my_commands(
        &self,
        params: &GetMyCommandsParams,
    ) -> Result<Vec<BotCommand>, crate::Error> {
        self.call("getMyCommands", params).await
    }

    /// See [getMyDefaultAdministratorRights](https://core.telegram.org/bots/api#getmydefaultadministratorrights). Returns `ChatAdministratorRights`.
    /// Use this method to get the current default administrator rights of the bot. Returns
    /// ChatAdministratorRights on success.
    pub async fn get_my_default_administrator_rights(
        &self,
        params: &GetMyDefaultAdministratorRightsParams,
    ) -> Result<ChatAdministratorRights, crate::Error> {
        self.call("getMyDefaultAdministratorRights", params).await
    }

    /// See [getMyDescription](https://core.telegram.org/bots/api#getmydescription). Returns `BotDescription`.
    /// Use this method to get the current bot description for the given user language. Returns
    /// BotDescription on success.
    pub async fn get_my_description(
        &self,
        params: &GetMyDescriptionParams,
    ) -> Result<BotDescription, crate::Error> {
        self.call("getMyDescription", params).await
    }

    /// See [getMyName](https://core.telegram.org/bots/api#getmyname). Returns `BotName`.
    /// Use this method to get the current bot name for the given user language. Returns BotName on
    /// success.
    pub async fn get_my_name(&self, params: &GetMyNameParams) -> Result<BotName, crate::Error> {
        self.call("getMyName", params).await
    }

    /// See [getMyShortDescription](https://core.telegram.org/bots/api#getmyshortdescription). Returns `BotShortDescription`.
    /// Use this method to get the current bot short description for the given user language. Returns
    /// BotShortDescription on success.
    pub async fn get_my_short_description(
        &self,
        params: &GetMyShortDescriptionParams,
    ) -> Result<BotShortDescription, crate::Error> {
        self.call("getMyShortDescription", params).await
    }

    /// See [getMyStarBalance](https://core.telegram.org/bots/api#getmystarbalance). Returns `StarAmount`.
    /// A method to get the current Telegram Stars balance of the bot. Requires no parameters. On success,
    /// returns a StarAmount object.
    pub async fn get_my_star_balance(
        &self,
        params: &GetMyStarBalanceParams,
    ) -> Result<StarAmount, crate::Error> {
        self.call("getMyStarBalance", params).await
    }

    /// See [getStarTransactions](https://core.telegram.org/bots/api#getstartransactions). Returns `StarTransactions`.
    /// Returns the bot's Telegram Star transactions in chronological order. On success, returns a
    /// StarTransactions object.
    pub async fn get_star_transactions(
        &self,
        params: &GetStarTransactionsParams,
    ) -> Result<StarTransactions, crate::Error> {
        self.call("getStarTransactions", params).await
    }

    /// See [getStickerSet](https://core.telegram.org/bots/api#getstickerset). Returns `StickerSet`.
    /// Use this method to get a sticker set. On success, a StickerSet object is returned.
    pub async fn get_sticker_set(
        &self,
        params: &GetStickerSetParams,
    ) -> Result<StickerSet, crate::Error> {
        self.call("getStickerSet", params).await
    }

    /// See [getUpdates](https://core.telegram.org/bots/api#getupdates). Returns `Vec<Update>`.
    /// Use this method to receive incoming updates using long polling ( wiki ). Returns an Array of
    /// Update objects.
    pub async fn get_updates(
        &self,
        params: &GetUpdatesParams,
    ) -> Result<Vec<Update>, crate::Error> {
        self.call("getUpdates", params).await
    }

    /// See [getUserChatBoosts](https://core.telegram.org/bots/api#getuserchatboosts). Returns `UserChatBoosts`.
    /// Use this method to get the list of boosts added to a chat by a user. Requires administrator rights
    /// in the chat. Returns a UserChatBoosts object.
    pub async fn get_user_chat_boosts(
        &self,
        params: &GetUserChatBoostsParams,
    ) -> Result<UserChatBoosts, crate::Error> {
        self.call("getUserChatBoosts", params).await
    }

    /// See [getUserGifts](https://core.telegram.org/bots/api#getusergifts). Returns `OwnedGifts`.
    /// Returns the gifts owned and hosted by a user. Returns OwnedGifts on success.
    pub async fn get_user_gifts(
        &self,
        params: &GetUserGiftsParams,
    ) -> Result<OwnedGifts, crate::Error> {
        self.call("getUserGifts", params).await
    }

    /// See [getUserPersonalChatMessages](https://core.telegram.org/bots/api#getuserpersonalchatmessages). Returns `Vec<Message>`.
    /// Use this method to get the last messages from the personal chat (i.e., the chat currently added to
    /// their profile) of a given user. On success, an Array of Message objects is returned.
    pub async fn get_user_personal_chat_messages(
        &self,
        params: &GetUserPersonalChatMessagesParams,
    ) -> Result<Vec<Message>, crate::Error> {
        self.call("getUserPersonalChatMessages", params).await
    }

    /// See [getUserProfileAudios](https://core.telegram.org/bots/api#getuserprofileaudios). Returns `UserProfileAudios`.
    /// Use this method to get a list of profile audios for a user. Returns a UserProfileAudios object.
    pub async fn get_user_profile_audios(
        &self,
        params: &GetUserProfileAudiosParams,
    ) -> Result<UserProfileAudios, crate::Error> {
        self.call("getUserProfileAudios", params).await
    }

    /// See [getUserProfilePhotos](https://core.telegram.org/bots/api#getuserprofilephotos). Returns `UserProfilePhotos`.
    /// Use this method to get a list of profile pictures for a user. Returns a UserProfilePhotos object.
    pub async fn get_user_profile_photos(
        &self,
        params: &GetUserProfilePhotosParams,
    ) -> Result<UserProfilePhotos, crate::Error> {
        self.call("getUserProfilePhotos", params).await
    }

    /// See [getWebhookInfo](https://core.telegram.org/bots/api#getwebhookinfo). Returns `WebhookInfo`.
    /// Use this method to get current webhook status. Requires no parameters. On success, returns a
    /// WebhookInfo object. If the bot is using getUpdates , will return an object with the url field
    /// empty.
    pub async fn get_webhook_info(
        &self,
        params: &GetWebhookInfoParams,
    ) -> Result<WebhookInfo, crate::Error> {
        self.call("getWebhookInfo", params).await
    }

    /// See [giftPremiumSubscription](https://core.telegram.org/bots/api#giftpremiumsubscription). Returns `bool`.
    /// Gifts a Telegram Premium subscription to the given user. Returns True on success.
    pub async fn gift_premium_subscription(
        &self,
        params: &GiftPremiumSubscriptionParams,
    ) -> Result<bool, crate::Error> {
        self.call("giftPremiumSubscription", params).await
    }

    /// See [hideGeneralForumTopic](https://core.telegram.org/bots/api#hidegeneralforumtopic). Returns `bool`.
    /// Use this method to hide the 'General' topic in a forum supergroup chat. The bot must be an
    /// administrator in the chat for this to work and must have the can_manage_topics administrator
    /// rights. The topic will be automatically closed if it was open. Returns True on success.
    pub async fn hide_general_forum_topic(
        &self,
        params: &HideGeneralForumTopicParams,
    ) -> Result<bool, crate::Error> {
        self.call("hideGeneralForumTopic", params).await
    }

    /// See [leaveChat](https://core.telegram.org/bots/api#leavechat). Returns `bool`.
    /// Use this method for your bot to leave a group, supergroup or channel. Returns True on success.
    pub async fn leave_chat(&self, params: &LeaveChatParams) -> Result<bool, crate::Error> {
        self.call("leaveChat", params).await
    }

    /// See [logOut](https://core.telegram.org/bots/api#logout). Returns `bool`.
    /// Use this method to log out from the cloud Bot API server before launching the bot locally. You
    /// must log out the bot before running it locally, otherwise there is no guarantee that the bot will
    /// receive updates. After a successful call, you can immediately log in on a local server, but will
    /// not be able to log in back to the cloud Bot API server for 10 minutes. Returns True on success.
    /// Requires no parameters.
    pub async fn log_out(&self, params: &LogOutParams) -> Result<bool, crate::Error> {
        self.call("logOut", params).await
    }

    /// See [pinChatMessage](https://core.telegram.org/bots/api#pinchatmessage). Returns `bool`.
    /// Use this method to add a message to the list of pinned messages in a chat. In private chats and
    /// channel direct messages chats, all non-service messages can be pinned. Conversely, the bot must be
    /// an administrator with the 'can_pin_messages' right or the 'can_edit_messages' right to pin
    /// messages in groups and channels respectively. Returns True on success.
    pub async fn pin_chat_message(
        &self,
        params: &PinChatMessageParams,
    ) -> Result<bool, crate::Error> {
        self.call("pinChatMessage", params).await
    }

    /// See [postStory](https://core.telegram.org/bots/api#poststory). Returns `Story`.
    /// Posts a story on behalf of a managed business account. Requires the can_manage_stories business
    /// bot right. Returns Story on success.
    pub async fn post_story(&self, params: &PostStoryParams) -> Result<Story, crate::Error> {
        self.call("postStory", params).await
    }

    /// See [promoteChatMember](https://core.telegram.org/bots/api#promotechatmember). Returns `bool`.
    /// Use this method to promote or demote a user in a supergroup or a channel. The bot must be an
    /// administrator in the chat for this to work and must have the appropriate administrator rights.
    /// Pass False for all boolean parameters to demote a user. Returns True on success.
    pub async fn promote_chat_member(
        &self,
        params: &PromoteChatMemberParams,
    ) -> Result<bool, crate::Error> {
        self.call("promoteChatMember", params).await
    }

    /// See [readBusinessMessage](https://core.telegram.org/bots/api#readbusinessmessage). Returns `bool`.
    /// Marks incoming message as read on behalf of a business account. Requires the can_read_messages
    /// business bot right. Returns True on success.
    pub async fn read_business_message(
        &self,
        params: &ReadBusinessMessageParams,
    ) -> Result<bool, crate::Error> {
        self.call("readBusinessMessage", params).await
    }

    /// See [refundStarPayment](https://core.telegram.org/bots/api#refundstarpayment). Returns `bool`.
    /// Refunds a successful payment in Telegram Stars . Returns True on success.
    pub async fn refund_star_payment(
        &self,
        params: &RefundStarPaymentParams,
    ) -> Result<bool, crate::Error> {
        self.call("refundStarPayment", params).await
    }

    /// See [removeBusinessAccountProfilePhoto](https://core.telegram.org/bots/api#removebusinessaccountprofilephoto). Returns `bool`.
    /// Removes the current profile photo of a managed business account. Requires the
    /// can_edit_profile_photo business bot right. Returns True on success.
    pub async fn remove_business_account_profile_photo(
        &self,
        params: &RemoveBusinessAccountProfilePhotoParams,
    ) -> Result<bool, crate::Error> {
        self.call("removeBusinessAccountProfilePhoto", params).await
    }

    /// See [removeChatVerification](https://core.telegram.org/bots/api#removechatverification). Returns `bool`.
    /// Removes verification from a chat that is currently verified on behalf of the organization
    /// represented by the bot. Returns True on success.
    pub async fn remove_chat_verification(
        &self,
        params: &RemoveChatVerificationParams,
    ) -> Result<bool, crate::Error> {
        self.call("removeChatVerification", params).await
    }

    /// See [removeMyProfilePhoto](https://core.telegram.org/bots/api#removemyprofilephoto). Returns `bool`.
    /// Removes the profile photo of the bot. Requires no parameters. Returns True on success.
    pub async fn remove_my_profile_photo(
        &self,
        params: &RemoveMyProfilePhotoParams,
    ) -> Result<bool, crate::Error> {
        self.call("removeMyProfilePhoto", params).await
    }

    /// See [removeUserVerification](https://core.telegram.org/bots/api#removeuserverification). Returns `bool`.
    /// Removes verification from a user who is currently verified on behalf of the organization
    /// represented by the bot. Returns True on success.
    pub async fn remove_user_verification(
        &self,
        params: &RemoveUserVerificationParams,
    ) -> Result<bool, crate::Error> {
        self.call("removeUserVerification", params).await
    }

    /// See [reopenForumTopic](https://core.telegram.org/bots/api#reopenforumtopic). Returns `bool`.
    /// Use this method to reopen a closed topic in a forum supergroup chat. The bot must be an
    /// administrator in the chat for this to work and must have the can_manage_topics administrator
    /// rights, unless it is the creator of the topic. Returns True on success.
    pub async fn reopen_forum_topic(
        &self,
        params: &ReopenForumTopicParams,
    ) -> Result<bool, crate::Error> {
        self.call("reopenForumTopic", params).await
    }

    /// See [reopenGeneralForumTopic](https://core.telegram.org/bots/api#reopengeneralforumtopic). Returns `bool`.
    /// Use this method to reopen a closed 'General' topic in a forum supergroup chat. The bot must be an
    /// administrator in the chat for this to work and must have the can_manage_topics administrator
    /// rights. The topic will be automatically unhidden if it was hidden. Returns True on success.
    pub async fn reopen_general_forum_topic(
        &self,
        params: &ReopenGeneralForumTopicParams,
    ) -> Result<bool, crate::Error> {
        self.call("reopenGeneralForumTopic", params).await
    }

    /// See [replaceManagedBotToken](https://core.telegram.org/bots/api#replacemanagedbottoken). Returns `String`.
    /// Use this method to revoke the current token of a managed bot and generate a new one. Returns the
    /// new token as String on success.
    pub async fn replace_managed_bot_token(
        &self,
        params: &ReplaceManagedBotTokenParams,
    ) -> Result<String, crate::Error> {
        self.call("replaceManagedBotToken", params).await
    }

    /// See [replaceStickerInSet](https://core.telegram.org/bots/api#replacestickerinset). Returns `bool`.
    /// Use this method to replace an existing sticker in a sticker set with a new one. The method is
    /// equivalent to calling deleteStickerFromSet , then addStickerToSet , then setStickerPositionInSet .
    /// Returns True on success.
    pub async fn replace_sticker_in_set(
        &self,
        params: &ReplaceStickerInSetParams,
    ) -> Result<bool, crate::Error> {
        self.call("replaceStickerInSet", params).await
    }

    /// See [repostStory](https://core.telegram.org/bots/api#repoststory). Returns `Story`.
    /// Reposts a story on behalf of a business account from another business account. Both business
    /// accounts must be managed by the same bot, and the story on the source account must have been
    /// posted (or reposted) by the bot. Requires the can_manage_stories business bot right for both
    /// business accounts. Returns Story on success.
    pub async fn repost_story(&self, params: &RepostStoryParams) -> Result<Story, crate::Error> {
        self.call("repostStory", params).await
    }

    /// See [restrictChatMember](https://core.telegram.org/bots/api#restrictchatmember). Returns `bool`.
    /// Use this method to restrict a user in a supergroup. The bot must be an administrator in the
    /// supergroup for this to work and must have the appropriate administrator rights. Pass True for all
    /// permissions to lift restrictions from a user. Returns True on success.
    pub async fn restrict_chat_member(
        &self,
        params: &RestrictChatMemberParams,
    ) -> Result<bool, crate::Error> {
        self.call("restrictChatMember", params).await
    }

    /// See [revokeChatInviteLink](https://core.telegram.org/bots/api#revokechatinvitelink). Returns `ChatInviteLink`.
    /// Use this method to revoke an invite link created by the bot. If the primary link is revoked, a new
    /// link is automatically generated. The bot must be an administrator in the chat for this to work and
    /// must have the appropriate administrator rights. Returns the revoked invite link as ChatInviteLink
    /// object.
    pub async fn revoke_chat_invite_link(
        &self,
        params: &RevokeChatInviteLinkParams,
    ) -> Result<ChatInviteLink, crate::Error> {
        self.call("revokeChatInviteLink", params).await
    }

    /// See [savePreparedInlineMessage](https://core.telegram.org/bots/api#savepreparedinlinemessage). Returns `PreparedInlineMessage`.
    /// Stores a message that can be sent by a user of a Mini App. Returns a PreparedInlineMessage object.
    pub async fn save_prepared_inline_message(
        &self,
        params: &SavePreparedInlineMessageParams,
    ) -> Result<PreparedInlineMessage, crate::Error> {
        self.call("savePreparedInlineMessage", params).await
    }

    /// See [savePreparedKeyboardButton](https://core.telegram.org/bots/api#savepreparedkeyboardbutton). Returns `PreparedKeyboardButton`.
    /// Stores a keyboard button that can be used by a user within a Mini App. Returns a
    /// PreparedKeyboardButton object.
    pub async fn save_prepared_keyboard_button(
        &self,
        params: &SavePreparedKeyboardButtonParams,
    ) -> Result<PreparedKeyboardButton, crate::Error> {
        self.call("savePreparedKeyboardButton", params).await
    }

    /// See [sendAnimation](https://core.telegram.org/bots/api#sendanimation). Returns `Message`.
    /// Use this method to send animation files (GIF or H.264/MPEG-4 AVC video without sound). On success,
    /// the sent Message is returned. Bots can currently send animation files of up to 50 MB in size, this
    /// limit may be changed in the future.
    pub async fn send_animation(
        &self,
        params: &SendAnimationParams,
    ) -> Result<Message, crate::Error> {
        self.call("sendAnimation", params).await
    }

    /// See [sendAudio](https://core.telegram.org/bots/api#sendaudio). Returns `Message`.
    /// Use this method to send audio files, if you want Telegram clients to display them in the music
    /// player. Your audio must be in the .MP3 or .M4A format. On success, the sent Message is returned.
    /// Bots can currently send audio files of up to 50 MB in size, this limit may be changed in the
    /// future.
    pub async fn send_audio(&self, params: &SendAudioParams) -> Result<Message, crate::Error> {
        self.call("sendAudio", params).await
    }

    /// See [sendChatAction](https://core.telegram.org/bots/api#sendchataction). Returns `bool`.
    /// Use this method when you need to tell the user that something is happening on the bot's side. The
    /// status is set for 5 seconds or less (when a message arrives from your bot, Telegram clients clear
    /// its typing status). Returns True on success.
    pub async fn send_chat_action(
        &self,
        params: &SendChatActionParams,
    ) -> Result<bool, crate::Error> {
        self.call("sendChatAction", params).await
    }

    /// See [sendChatJoinRequestWebApp](https://core.telegram.org/bots/api#sendchatjoinrequestwebapp). Returns `bool`.
    /// Use this method to process a received chat join request query by showing a Mini App to the user
    /// before deciding the outcome. Call answerChatJoinRequestQuery to resolve the join request query
    /// based on the user interaction with the Mini App. Returns True on success.
    pub async fn send_chat_join_request_web_app(
        &self,
        params: &SendChatJoinRequestWebAppParams,
    ) -> Result<bool, crate::Error> {
        self.call("sendChatJoinRequestWebApp", params).await
    }

    /// See [sendChecklist](https://core.telegram.org/bots/api#sendchecklist). Returns `Message`.
    /// Use this method to send a checklist on behalf of a connected business account. On success, the
    /// sent Message is returned.
    pub async fn send_checklist(
        &self,
        params: &SendChecklistParams,
    ) -> Result<Message, crate::Error> {
        self.call("sendChecklist", params).await
    }

    /// See [sendContact](https://core.telegram.org/bots/api#sendcontact). Returns `Message`.
    /// Use this method to send phone contacts. On success, the sent Message is returned.
    pub async fn send_contact(&self, params: &SendContactParams) -> Result<Message, crate::Error> {
        self.call("sendContact", params).await
    }

    /// See [sendDice](https://core.telegram.org/bots/api#senddice). Returns `Message`.
    /// Use this method to send an animated emoji that will display a random value. On success, the sent
    /// Message is returned.
    pub async fn send_dice(&self, params: &SendDiceParams) -> Result<Message, crate::Error> {
        self.call("sendDice", params).await
    }

    /// See [sendDocument](https://core.telegram.org/bots/api#senddocument). Returns `Message`.
    /// Use this method to send general files. On success, the sent Message is returned. Bots can
    /// currently send files of any type of up to 50 MB in size, this limit may be changed in the future.
    pub async fn send_document(
        &self,
        params: &SendDocumentParams,
    ) -> Result<Message, crate::Error> {
        self.call("sendDocument", params).await
    }

    /// See [sendGame](https://core.telegram.org/bots/api#sendgame). Returns `Message`.
    /// Use this method to send a game. On success, the sent Message is returned.
    pub async fn send_game(&self, params: &SendGameParams) -> Result<Message, crate::Error> {
        self.call("sendGame", params).await
    }

    /// See [sendGift](https://core.telegram.org/bots/api#sendgift). Returns `bool`.
    /// Sends a gift to the given user or channel chat. The gift can't be converted to Telegram Stars by
    /// the receiver. Returns True on success.
    pub async fn send_gift(&self, params: &SendGiftParams) -> Result<bool, crate::Error> {
        self.call("sendGift", params).await
    }

    /// See [sendInvoice](https://core.telegram.org/bots/api#sendinvoice). Returns `Message`.
    /// Use this method to send invoices. On success, the sent Message is returned.
    pub async fn send_invoice(&self, params: &SendInvoiceParams) -> Result<Message, crate::Error> {
        self.call("sendInvoice", params).await
    }

    /// See [sendLivePhoto](https://core.telegram.org/bots/api#sendlivephoto). Returns `Message`.
    /// Use this method to send live photos. On success, the sent Message is returned.
    pub async fn send_live_photo(
        &self,
        params: &SendLivePhotoParams,
    ) -> Result<Message, crate::Error> {
        self.call("sendLivePhoto", params).await
    }

    /// See [sendLocation](https://core.telegram.org/bots/api#sendlocation). Returns `Message`.
    /// Use this method to send point on the map. On success, the sent Message is returned.
    pub async fn send_location(
        &self,
        params: &SendLocationParams,
    ) -> Result<Message, crate::Error> {
        self.call("sendLocation", params).await
    }

    /// See [sendMediaGroup](https://core.telegram.org/bots/api#sendmediagroup). Returns `Vec<Message>`.
    /// Use this method to send a group of photos, live photos, videos, documents or audios as an album.
    /// Documents and audio files can be only grouped in an album with messages of the same type. On
    /// success, an Array of Message objects that were sent is returned.
    pub async fn send_media_group(
        &self,
        params: &SendMediaGroupParams,
    ) -> Result<Vec<Message>, crate::Error> {
        self.call("sendMediaGroup", params).await
    }

    /// See [sendMessage](https://core.telegram.org/bots/api#sendmessage). Returns `Message`.
    /// Use this method to send text messages. On success, the sent Message is returned.
    pub async fn send_message(&self, params: &SendMessageParams) -> Result<Message, crate::Error> {
        self.call("sendMessage", params).await
    }

    /// See [sendMessageDraft](https://core.telegram.org/bots/api#sendmessagedraft). Returns `bool`.
    /// Use this method to stream a partial message to a user while the message is being generated. Note
    /// that the streamed draft is ephemeral and acts as a temporary 30-second preview - once the output
    /// is finalized, you must call sendMessage with the complete message to persist it in the user's
    /// chat. Returns True on success.
    pub async fn send_message_draft(
        &self,
        params: &SendMessageDraftParams,
    ) -> Result<bool, crate::Error> {
        self.call("sendMessageDraft", params).await
    }

    /// See [sendPaidMedia](https://core.telegram.org/bots/api#sendpaidmedia). Returns `Message`.
    /// Use this method to send paid media. On success, the sent Message is returned.
    pub async fn send_paid_media(
        &self,
        params: &SendPaidMediaParams,
    ) -> Result<Message, crate::Error> {
        self.call("sendPaidMedia", params).await
    }

    /// See [sendPhoto](https://core.telegram.org/bots/api#sendphoto). Returns `Message`.
    /// Use this method to send photos. On success, the sent Message is returned.
    pub async fn send_photo(&self, params: &SendPhotoParams) -> Result<Message, crate::Error> {
        self.call("sendPhoto", params).await
    }

    /// See [sendPoll](https://core.telegram.org/bots/api#sendpoll). Returns `Message`.
    /// Use this method to send a native poll. On success, the sent Message is returned.
    pub async fn send_poll(&self, params: &SendPollParams) -> Result<Message, crate::Error> {
        self.call("sendPoll", params).await
    }

    /// See [sendRichMessage](https://core.telegram.org/bots/api#sendrichmessage). Returns `Message`.
    /// Use this method to send rich messages. If the message contains a block with a media element, then
    /// the bot must have the right to send the media to the chat. On success, the sent Message is
    /// returned.
    pub async fn send_rich_message(
        &self,
        params: &SendRichMessageParams,
    ) -> Result<Message, crate::Error> {
        self.call("sendRichMessage", params).await
    }

    /// See [sendRichMessageDraft](https://core.telegram.org/bots/api#sendrichmessagedraft). Returns `bool`.
    /// Use this method to stream a partial rich message to a user while the message is being generated.
    /// Note that the streamed draft is ephemeral and acts as a temporary 30-second preview - once the
    /// output is finalized, you must call sendRichMessage with the complete message to persist it in the
    /// user's chat. Returns True on success.
    pub async fn send_rich_message_draft(
        &self,
        params: &SendRichMessageDraftParams,
    ) -> Result<bool, crate::Error> {
        self.call("sendRichMessageDraft", params).await
    }

    /// See [sendSticker](https://core.telegram.org/bots/api#sendsticker). Returns `Message`.
    /// Use this method to send static .WEBP, animated .TGS, or video .WEBM stickers. On success, the sent
    /// Message is returned.
    pub async fn send_sticker(&self, params: &SendStickerParams) -> Result<Message, crate::Error> {
        self.call("sendSticker", params).await
    }

    /// See [sendVenue](https://core.telegram.org/bots/api#sendvenue). Returns `Message`.
    /// Use this method to send information about a venue. On success, the sent Message is returned.
    pub async fn send_venue(&self, params: &SendVenueParams) -> Result<Message, crate::Error> {
        self.call("sendVenue", params).await
    }

    /// See [sendVideo](https://core.telegram.org/bots/api#sendvideo). Returns `Message`.
    /// Use this method to send video files, Telegram clients support MPEG4 videos (other formats may be
    /// sent as Document ). On success, the sent Message is returned. Bots can currently send video files
    /// of up to 50 MB in size, this limit may be changed in the future.
    pub async fn send_video(&self, params: &SendVideoParams) -> Result<Message, crate::Error> {
        self.call("sendVideo", params).await
    }

    /// See [sendVideoNote](https://core.telegram.org/bots/api#sendvideonote). Returns `Message`.
    /// Use this method to send a rounded square MPEG4 video of up to 1 minute long. On success, the sent
    /// Message is returned.
    pub async fn send_video_note(
        &self,
        params: &SendVideoNoteParams,
    ) -> Result<Message, crate::Error> {
        self.call("sendVideoNote", params).await
    }

    /// See [sendVoice](https://core.telegram.org/bots/api#sendvoice). Returns `Message`.
    /// Use this method to send audio files, if you want Telegram clients to display the file as a
    /// playable voice message. For this to work, your audio must be in an .OGG file encoded with OPUS, or
    /// in .MP3 format, or in .M4A format (other formats may be sent as Audio or Document ). On success,
    /// the sent Message is returned. Bots can currently send voice messages of up to 50 MB in size, this
    /// limit may be changed in the future.
    pub async fn send_voice(&self, params: &SendVoiceParams) -> Result<Message, crate::Error> {
        self.call("sendVoice", params).await
    }

    /// See [setBusinessAccountBio](https://core.telegram.org/bots/api#setbusinessaccountbio). Returns `bool`.
    /// Changes the bio of a managed business account. Requires the can_change_bio business bot right.
    /// Returns True on success.
    pub async fn set_business_account_bio(
        &self,
        params: &SetBusinessAccountBioParams,
    ) -> Result<bool, crate::Error> {
        self.call("setBusinessAccountBio", params).await
    }

    /// See [setBusinessAccountGiftSettings](https://core.telegram.org/bots/api#setbusinessaccountgiftsettings). Returns `bool`.
    /// Changes the privacy settings pertaining to incoming gifts in a managed business account. Requires
    /// the can_change_gift_settings business bot right. Returns True on success.
    pub async fn set_business_account_gift_settings(
        &self,
        params: &SetBusinessAccountGiftSettingsParams,
    ) -> Result<bool, crate::Error> {
        self.call("setBusinessAccountGiftSettings", params).await
    }

    /// See [setBusinessAccountName](https://core.telegram.org/bots/api#setbusinessaccountname). Returns `bool`.
    /// Changes the first and last name of a managed business account. Requires the can_change_name
    /// business bot right. Returns True on success.
    pub async fn set_business_account_name(
        &self,
        params: &SetBusinessAccountNameParams,
    ) -> Result<bool, crate::Error> {
        self.call("setBusinessAccountName", params).await
    }

    /// See [setBusinessAccountProfilePhoto](https://core.telegram.org/bots/api#setbusinessaccountprofilephoto). Returns `bool`.
    /// Changes the profile photo of a managed business account. Requires the can_edit_profile_photo
    /// business bot right. Returns True on success.
    pub async fn set_business_account_profile_photo(
        &self,
        params: &SetBusinessAccountProfilePhotoParams,
    ) -> Result<bool, crate::Error> {
        self.call("setBusinessAccountProfilePhoto", params).await
    }

    /// See [setBusinessAccountUsername](https://core.telegram.org/bots/api#setbusinessaccountusername). Returns `bool`.
    /// Changes the username of a managed business account. Requires the can_change_username business bot
    /// right. Returns True on success.
    pub async fn set_business_account_username(
        &self,
        params: &SetBusinessAccountUsernameParams,
    ) -> Result<bool, crate::Error> {
        self.call("setBusinessAccountUsername", params).await
    }

    /// See [setChatAdministratorCustomTitle](https://core.telegram.org/bots/api#setchatadministratorcustomtitle). Returns `bool`.
    /// Use this method to set a custom title for an administrator in a supergroup promoted by the bot.
    /// Returns True on success.
    pub async fn set_chat_administrator_custom_title(
        &self,
        params: &SetChatAdministratorCustomTitleParams,
    ) -> Result<bool, crate::Error> {
        self.call("setChatAdministratorCustomTitle", params).await
    }

    /// See [setChatDescription](https://core.telegram.org/bots/api#setchatdescription). Returns `bool`.
    /// Use this method to change the description of a group, a supergroup or a channel. The bot must be
    /// an administrator in the chat for this to work and must have the appropriate administrator rights.
    /// Returns True on success.
    pub async fn set_chat_description(
        &self,
        params: &SetChatDescriptionParams,
    ) -> Result<bool, crate::Error> {
        self.call("setChatDescription", params).await
    }

    /// See [setChatMemberTag](https://core.telegram.org/bots/api#setchatmembertag). Returns `bool`.
    /// Use this method to set a tag for a regular member in a group or a supergroup. The bot must be an
    /// administrator in the chat for this to work and must have the can_manage_tags administrator right.
    /// Returns True on success.
    pub async fn set_chat_member_tag(
        &self,
        params: &SetChatMemberTagParams,
    ) -> Result<bool, crate::Error> {
        self.call("setChatMemberTag", params).await
    }

    /// See [setChatMenuButton](https://core.telegram.org/bots/api#setchatmenubutton). Returns `bool`.
    /// Use this method to change the bot's menu button in a private chat, or the default menu button.
    /// Returns True on success.
    pub async fn set_chat_menu_button(
        &self,
        params: &SetChatMenuButtonParams,
    ) -> Result<bool, crate::Error> {
        self.call("setChatMenuButton", params).await
    }

    /// See [setChatPermissions](https://core.telegram.org/bots/api#setchatpermissions). Returns `bool`.
    /// Use this method to set default chat permissions for all members. The bot must be an administrator
    /// in the group or a supergroup for this to work and must have the can_restrict_members administrator
    /// rights. Returns True on success.
    pub async fn set_chat_permissions(
        &self,
        params: &SetChatPermissionsParams,
    ) -> Result<bool, crate::Error> {
        self.call("setChatPermissions", params).await
    }

    /// See [setChatPhoto](https://core.telegram.org/bots/api#setchatphoto). Returns `bool`.
    /// Use this method to set a new profile photo for the chat. Photos can't be changed for private
    /// chats. The bot must be an administrator in the chat for this to work and must have the appropriate
    /// administrator rights. Returns True on success.
    pub async fn set_chat_photo(&self, params: &SetChatPhotoParams) -> Result<bool, crate::Error> {
        self.call("setChatPhoto", params).await
    }

    /// See [setChatStickerSet](https://core.telegram.org/bots/api#setchatstickerset). Returns `bool`.
    /// Use this method to set a new group sticker set for a supergroup. The bot must be an administrator
    /// in the chat for this to work and must have the appropriate administrator rights. Use the field
    /// can_set_sticker_set optionally returned in getChat requests to check if the bot can use this
    /// method. Returns True on success.
    pub async fn set_chat_sticker_set(
        &self,
        params: &SetChatStickerSetParams,
    ) -> Result<bool, crate::Error> {
        self.call("setChatStickerSet", params).await
    }

    /// See [setChatTitle](https://core.telegram.org/bots/api#setchattitle). Returns `bool`.
    /// Use this method to change the title of a chat. Titles can't be changed for private chats. The bot
    /// must be an administrator in the chat for this to work and must have the appropriate administrator
    /// rights. Returns True on success.
    pub async fn set_chat_title(&self, params: &SetChatTitleParams) -> Result<bool, crate::Error> {
        self.call("setChatTitle", params).await
    }

    /// See [setCustomEmojiStickerSetThumbnail](https://core.telegram.org/bots/api#setcustomemojistickersetthumbnail). Returns `bool`.
    /// Use this method to set the thumbnail of a custom emoji sticker set. Returns True on success.
    pub async fn set_custom_emoji_sticker_set_thumbnail(
        &self,
        params: &SetCustomEmojiStickerSetThumbnailParams,
    ) -> Result<bool, crate::Error> {
        self.call("setCustomEmojiStickerSetThumbnail", params).await
    }

    /// See [setGameScore](https://core.telegram.org/bots/api#setgamescore). Returns `MessageOrBool`.
    /// Use this method to set the score of the specified user in a game message. On success, if the
    /// message is not an inline message, the Message is returned, otherwise True is returned. Returns an
    /// error, if the new score is not greater than the user's current score in the chat and force is
    /// False .
    pub async fn set_game_score(
        &self,
        params: &SetGameScoreParams,
    ) -> Result<MessageOrBool, crate::Error> {
        self.call("setGameScore", params).await
    }

    /// See [setManagedBotAccessSettings](https://core.telegram.org/bots/api#setmanagedbotaccesssettings). Returns `bool`.
    /// Use this method to change the access settings of a managed bot. Returns True on success.
    pub async fn set_managed_bot_access_settings(
        &self,
        params: &SetManagedBotAccessSettingsParams,
    ) -> Result<bool, crate::Error> {
        self.call("setManagedBotAccessSettings", params).await
    }

    /// See [setMessageReaction](https://core.telegram.org/bots/api#setmessagereaction). Returns `bool`.
    /// Use this method to change the chosen reactions on a message. Service messages of some types can't
    /// be reacted to. Automatically forwarded messages from a channel to its discussion group have the
    /// same available reactions as messages in the channel. Bots can't use paid reactions. Returns True
    /// on success.
    pub async fn set_message_reaction(
        &self,
        params: &SetMessageReactionParams,
    ) -> Result<bool, crate::Error> {
        self.call("setMessageReaction", params).await
    }

    /// See [setMyCommands](https://core.telegram.org/bots/api#setmycommands). Returns `bool`.
    /// Use this method to change the list of the bot's commands. See this manual for more details about
    /// bot commands. Returns True on success.
    pub async fn set_my_commands(
        &self,
        params: &SetMyCommandsParams,
    ) -> Result<bool, crate::Error> {
        self.call("setMyCommands", params).await
    }

    /// See [setMyDefaultAdministratorRights](https://core.telegram.org/bots/api#setmydefaultadministratorrights). Returns `bool`.
    /// Use this method to change the default administrator rights requested by the bot when it's added as
    /// an administrator to groups or channels. These rights will be suggested to users, but they are free
    /// to modify the list before adding the bot. Returns True on success.
    pub async fn set_my_default_administrator_rights(
        &self,
        params: &SetMyDefaultAdministratorRightsParams,
    ) -> Result<bool, crate::Error> {
        self.call("setMyDefaultAdministratorRights", params).await
    }

    /// See [setMyDescription](https://core.telegram.org/bots/api#setmydescription). Returns `bool`.
    /// Use this method to change the bot's description, which is shown in the chat with the bot if the
    /// chat is empty. Returns True on success.
    pub async fn set_my_description(
        &self,
        params: &SetMyDescriptionParams,
    ) -> Result<bool, crate::Error> {
        self.call("setMyDescription", params).await
    }

    /// See [setMyName](https://core.telegram.org/bots/api#setmyname). Returns `bool`.
    /// Use this method to change the bot's name. Returns True on success.
    pub async fn set_my_name(&self, params: &SetMyNameParams) -> Result<bool, crate::Error> {
        self.call("setMyName", params).await
    }

    /// See [setMyProfilePhoto](https://core.telegram.org/bots/api#setmyprofilephoto). Returns `bool`.
    /// Changes the profile photo of the bot. Returns True on success.
    pub async fn set_my_profile_photo(
        &self,
        params: &SetMyProfilePhotoParams,
    ) -> Result<bool, crate::Error> {
        self.call("setMyProfilePhoto", params).await
    }

    /// See [setMyShortDescription](https://core.telegram.org/bots/api#setmyshortdescription). Returns `bool`.
    /// Use this method to change the bot's short description, which is shown on the bot's profile page
    /// and is sent together with the link when users share the bot. Returns True on success.
    pub async fn set_my_short_description(
        &self,
        params: &SetMyShortDescriptionParams,
    ) -> Result<bool, crate::Error> {
        self.call("setMyShortDescription", params).await
    }

    /// See [setPassportDataErrors](https://core.telegram.org/bots/api#setpassportdataerrors). Returns `bool`.
    /// Informs a user that some of the Telegram Passport elements they provided contains errors. The user
    /// will not be able to re-submit their Passport to you until the errors are fixed (the contents of
    /// the field for which you returned the error must change). Returns True on success.
    pub async fn set_passport_data_errors(
        &self,
        params: &SetPassportDataErrorsParams,
    ) -> Result<bool, crate::Error> {
        self.call("setPassportDataErrors", params).await
    }

    /// See [setStickerEmojiList](https://core.telegram.org/bots/api#setstickeremojilist). Returns `bool`.
    /// Use this method to change the list of emoji assigned to a regular or custom emoji sticker. The
    /// sticker must belong to a sticker set created by the bot. Returns True on success.
    pub async fn set_sticker_emoji_list(
        &self,
        params: &SetStickerEmojiListParams,
    ) -> Result<bool, crate::Error> {
        self.call("setStickerEmojiList", params).await
    }

    /// See [setStickerKeywords](https://core.telegram.org/bots/api#setstickerkeywords). Returns `bool`.
    /// Use this method to change search keywords assigned to a regular or custom emoji sticker. The
    /// sticker must belong to a sticker set created by the bot. Returns True on success.
    pub async fn set_sticker_keywords(
        &self,
        params: &SetStickerKeywordsParams,
    ) -> Result<bool, crate::Error> {
        self.call("setStickerKeywords", params).await
    }

    /// See [setStickerMaskPosition](https://core.telegram.org/bots/api#setstickermaskposition). Returns `bool`.
    /// Use this method to change the mask position of a mask sticker. The sticker must belong to a
    /// sticker set that was created by the bot. Returns True on success.
    pub async fn set_sticker_mask_position(
        &self,
        params: &SetStickerMaskPositionParams,
    ) -> Result<bool, crate::Error> {
        self.call("setStickerMaskPosition", params).await
    }

    /// See [setStickerPositionInSet](https://core.telegram.org/bots/api#setstickerpositioninset). Returns `bool`.
    /// Use this method to move a sticker in a set created by the bot to a specific position. Returns True
    /// on success.
    pub async fn set_sticker_position_in_set(
        &self,
        params: &SetStickerPositionInSetParams,
    ) -> Result<bool, crate::Error> {
        self.call("setStickerPositionInSet", params).await
    }

    /// See [setStickerSetThumbnail](https://core.telegram.org/bots/api#setstickersetthumbnail). Returns `bool`.
    /// Use this method to set the thumbnail of a regular or mask sticker set. The format of the thumbnail
    /// file must match the format of the stickers in the set. Returns True on success.
    pub async fn set_sticker_set_thumbnail(
        &self,
        params: &SetStickerSetThumbnailParams,
    ) -> Result<bool, crate::Error> {
        self.call("setStickerSetThumbnail", params).await
    }

    /// See [setStickerSetTitle](https://core.telegram.org/bots/api#setstickersettitle). Returns `bool`.
    /// Use this method to set the title of a created sticker set. Returns True on success.
    pub async fn set_sticker_set_title(
        &self,
        params: &SetStickerSetTitleParams,
    ) -> Result<bool, crate::Error> {
        self.call("setStickerSetTitle", params).await
    }

    /// See [setUserEmojiStatus](https://core.telegram.org/bots/api#setuseremojistatus). Returns `bool`.
    /// Changes the emoji status for a given user that previously allowed the bot to manage their emoji
    /// status via the Mini App method requestEmojiStatusAccess . Returns True on success.
    pub async fn set_user_emoji_status(
        &self,
        params: &SetUserEmojiStatusParams,
    ) -> Result<bool, crate::Error> {
        self.call("setUserEmojiStatus", params).await
    }

    /// See [setWebhook](https://core.telegram.org/bots/api#setwebhook). Returns `bool`.
    /// Use this method to specify a URL and receive incoming updates via an outgoing webhook. Whenever
    /// there is an update for the bot, we will send an HTTPS POST request to the specified URL,
    /// containing a JSON-serialized Update . In case of an unsuccessful request (a request with response
    /// HTTP status code different from 2XY ), we will repeat the request and give up after a reasonable
    /// amount of attempts. Returns True on success.
    pub async fn set_webhook(&self, params: &SetWebhookParams) -> Result<bool, crate::Error> {
        self.call("setWebhook", params).await
    }

    /// See [stopMessageLiveLocation](https://core.telegram.org/bots/api#stopmessagelivelocation). Returns `MessageOrBool`.
    /// Use this method to stop updating a live location message before live_period expires. On success,
    /// if the message is not an inline message, the edited Message is returned, otherwise True is
    /// returned.
    pub async fn stop_message_live_location(
        &self,
        params: &StopMessageLiveLocationParams,
    ) -> Result<MessageOrBool, crate::Error> {
        self.call("stopMessageLiveLocation", params).await
    }

    /// See [stopPoll](https://core.telegram.org/bots/api#stoppoll). Returns `Poll`.
    /// Use this method to stop a poll which was sent by the bot. On success, the stopped Poll is
    /// returned.
    pub async fn stop_poll(&self, params: &StopPollParams) -> Result<Poll, crate::Error> {
        self.call("stopPoll", params).await
    }

    /// See [transferBusinessAccountStars](https://core.telegram.org/bots/api#transferbusinessaccountstars). Returns `bool`.
    /// Transfers Telegram Stars from the business account balance to the bot's balance. Requires the
    /// can_transfer_stars business bot right. Returns True on success.
    pub async fn transfer_business_account_stars(
        &self,
        params: &TransferBusinessAccountStarsParams,
    ) -> Result<bool, crate::Error> {
        self.call("transferBusinessAccountStars", params).await
    }

    /// See [transferGift](https://core.telegram.org/bots/api#transfergift). Returns `bool`.
    /// Transfers an owned unique gift to another user. Requires the can_transfer_and_upgrade_gifts
    /// business bot right. Requires can_transfer_stars business bot right if the transfer is paid.
    /// Returns True on success.
    pub async fn transfer_gift(&self, params: &TransferGiftParams) -> Result<bool, crate::Error> {
        self.call("transferGift", params).await
    }

    /// See [unbanChatMember](https://core.telegram.org/bots/api#unbanchatmember). Returns `bool`.
    /// Use this method to unban a previously banned user in a supergroup or channel. The user will not
    /// return to the group or channel automatically, but will be able to join via link, etc. The bot must
    /// be an administrator for this to work. By default, this method guarantees that after the call the
    /// user is not a member of the chat, but will be able to join it. So if the user is a member of the
    /// chat they will also be removed from the chat. If you don't want this, use the parameter
    /// only_if_banned . Returns True on success.
    pub async fn unban_chat_member(
        &self,
        params: &UnbanChatMemberParams,
    ) -> Result<bool, crate::Error> {
        self.call("unbanChatMember", params).await
    }

    /// See [unbanChatSenderChat](https://core.telegram.org/bots/api#unbanchatsenderchat). Returns `bool`.
    /// Use this method to unban a previously banned channel chat in a supergroup or channel. The bot must
    /// be an administrator for this to work and must have the appropriate administrator rights. Returns
    /// True on success.
    pub async fn unban_chat_sender_chat(
        &self,
        params: &UnbanChatSenderChatParams,
    ) -> Result<bool, crate::Error> {
        self.call("unbanChatSenderChat", params).await
    }

    /// See [unhideGeneralForumTopic](https://core.telegram.org/bots/api#unhidegeneralforumtopic). Returns `bool`.
    /// Use this method to unhide the 'General' topic in a forum supergroup chat. The bot must be an
    /// administrator in the chat for this to work and must have the can_manage_topics administrator
    /// rights. Returns True on success.
    pub async fn unhide_general_forum_topic(
        &self,
        params: &UnhideGeneralForumTopicParams,
    ) -> Result<bool, crate::Error> {
        self.call("unhideGeneralForumTopic", params).await
    }

    /// See [unpinAllChatMessages](https://core.telegram.org/bots/api#unpinallchatmessages). Returns `bool`.
    /// Use this method to clear the list of pinned messages in a chat. In private chats and channel
    /// direct messages chats, no additional rights are required to unpin all pinned messages. Conversely,
    /// the bot must be an administrator with the 'can_pin_messages' right or the 'can_edit_messages'
    /// right to unpin all pinned messages in groups and channels respectively. Returns True on success.
    pub async fn unpin_all_chat_messages(
        &self,
        params: &UnpinAllChatMessagesParams,
    ) -> Result<bool, crate::Error> {
        self.call("unpinAllChatMessages", params).await
    }

    /// See [unpinAllForumTopicMessages](https://core.telegram.org/bots/api#unpinallforumtopicmessages). Returns `bool`.
    /// Use this method to clear the list of pinned messages in a forum topic in a forum supergroup chat
    /// or a private chat with a user. In the case of a supergroup chat the bot must be an administrator
    /// in the chat for this to work and must have the can_pin_messages administrator right in the
    /// supergroup. Returns True on success.
    pub async fn unpin_all_forum_topic_messages(
        &self,
        params: &UnpinAllForumTopicMessagesParams,
    ) -> Result<bool, crate::Error> {
        self.call("unpinAllForumTopicMessages", params).await
    }

    /// See [unpinAllGeneralForumTopicMessages](https://core.telegram.org/bots/api#unpinallgeneralforumtopicmessages). Returns `bool`.
    /// Use this method to clear the list of pinned messages in a General forum topic. The bot must be an
    /// administrator in the chat for this to work and must have the can_pin_messages administrator right
    /// in the supergroup. Returns True on success.
    pub async fn unpin_all_general_forum_topic_messages(
        &self,
        params: &UnpinAllGeneralForumTopicMessagesParams,
    ) -> Result<bool, crate::Error> {
        self.call("unpinAllGeneralForumTopicMessages", params).await
    }

    /// See [unpinChatMessage](https://core.telegram.org/bots/api#unpinchatmessage). Returns `bool`.
    /// Use this method to remove a message from the list of pinned messages in a chat. In private chats
    /// and channel direct messages chats, all messages can be unpinned. Conversely, the bot must be an
    /// administrator with the 'can_pin_messages' right or the 'can_edit_messages' right to unpin messages
    /// in groups and channels respectively. Returns True on success.
    pub async fn unpin_chat_message(
        &self,
        params: &UnpinChatMessageParams,
    ) -> Result<bool, crate::Error> {
        self.call("unpinChatMessage", params).await
    }

    /// See [upgradeGift](https://core.telegram.org/bots/api#upgradegift). Returns `bool`.
    /// Upgrades a given regular gift to a unique gift. Requires the can_transfer_and_upgrade_gifts
    /// business bot right. Additionally requires the can_transfer_stars business bot right if the upgrade
    /// is paid. Returns True on success.
    pub async fn upgrade_gift(&self, params: &UpgradeGiftParams) -> Result<bool, crate::Error> {
        self.call("upgradeGift", params).await
    }

    /// See [uploadStickerFile](https://core.telegram.org/bots/api#uploadstickerfile). Returns `File`.
    /// Use this method to upload a file with a sticker for later use in the createNewStickerSet ,
    /// addStickerToSet , or replaceStickerInSet methods (the file can be used multiple times). Returns
    /// the uploaded File on success.
    pub async fn upload_sticker_file(
        &self,
        params: &UploadStickerFileParams,
    ) -> Result<File, crate::Error> {
        self.call("uploadStickerFile", params).await
    }

    /// See [verifyChat](https://core.telegram.org/bots/api#verifychat). Returns `bool`.
    /// Verifies a chat on behalf of the organization which is represented by the bot. Returns True on
    /// success.
    pub async fn verify_chat(&self, params: &VerifyChatParams) -> Result<bool, crate::Error> {
        self.call("verifyChat", params).await
    }

    /// See [verifyUser](https://core.telegram.org/bots/api#verifyuser). Returns `bool`.
    /// Verifies a user on behalf of the organization which is represented by the bot. Returns True on
    /// success.
    pub async fn verify_user(&self, params: &VerifyUserParams) -> Result<bool, crate::Error> {
        self.call("verifyUser", params).await
    }
}
