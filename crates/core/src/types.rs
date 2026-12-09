// GENERATED FILE — do not edit by hand.
// Source: apigen IR v1 · Bot API 10.3 (August 24, 2026)
// Regenerate: cargo run -p codegen -- tools/codegen/testdata/<ir.json> crates/core/src
//
// Object types decoded from Telegram responses. Unknown API keys are ignored,
// mirroring the Go SDK's tolerant decoding posture.

use serde::{Deserialize, Serialize};

/// Union of `Message`, `bool` as documented by a composite field or return expression.
///
/// Decoding relies on JSON-shape disjointness between members
/// (`#[serde(untagged)]`); more-specific required-field supersets precede subsets.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MessageOrBool {
    Message(Box<Message>),
    Boolean(bool),
}

/// Union of `BackgroundFillSolid`, `BackgroundFillGradient`, `BackgroundFillFreeformGradient` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum BackgroundFill {
    BackgroundFillSolid(BackgroundFillSolid),
    BackgroundFillGradient(BackgroundFillGradient),
    BackgroundFillFreeformGradient(BackgroundFillFreeformGradient),
}

impl<'de> serde::Deserialize<'de> for BackgroundFill {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("solid") => 0usize,
            Some("gradient") => 1usize,
            Some("freeform_gradient") => 2usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `BackgroundFill` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `BackgroundFill`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value(value)
                .map(BackgroundFill::BackgroundFillSolid)
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value(value)
                .map(BackgroundFill::BackgroundFillGradient)
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value(value)
                .map(BackgroundFill::BackgroundFillFreeformGradient)
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `BackgroundTypeFill`, `BackgroundTypeWallpaper`, `BackgroundTypePattern`, `BackgroundTypeChatTheme` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum BackgroundType {
    BackgroundTypeFill(BackgroundTypeFill),
    BackgroundTypeWallpaper(Box<BackgroundTypeWallpaper>),
    BackgroundTypePattern(Box<BackgroundTypePattern>),
    BackgroundTypeChatTheme(BackgroundTypeChatTheme),
}

impl<'de> serde::Deserialize<'de> for BackgroundType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("fill") => 0usize,
            Some("wallpaper") => 1usize,
            Some("pattern") => 2usize,
            Some("chat_theme") => 3usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `BackgroundType` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `BackgroundType`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value(value)
                .map(BackgroundType::BackgroundTypeFill)
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value::<BackgroundTypeWallpaper>(value)
                .map(|inner| BackgroundType::BackgroundTypeWallpaper(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value::<BackgroundTypePattern>(value)
                .map(|inner| BackgroundType::BackgroundTypePattern(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            3 => serde_json::from_value(value)
                .map(BackgroundType::BackgroundTypeChatTheme)
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `BotCommandScopeDefault`, `BotCommandScopeAllPrivateChats`, `BotCommandScopeAllGroupChats`, `BotCommandScopeAllChatAdministrators`, `BotCommandScopeChat`, `BotCommandScopeChatAdministrators`, `BotCommandScopeChatMember` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum BotCommandScope {
    BotCommandScopeDefault(BotCommandScopeDefault),
    BotCommandScopeAllPrivateChats(BotCommandScopeAllPrivateChats),
    BotCommandScopeAllGroupChats(BotCommandScopeAllGroupChats),
    BotCommandScopeAllChatAdministrators(BotCommandScopeAllChatAdministrators),
    BotCommandScopeChat(BotCommandScopeChat),
    BotCommandScopeChatAdministrators(BotCommandScopeChatAdministrators),
    BotCommandScopeChatMember(BotCommandScopeChatMember),
}

impl<'de> serde::Deserialize<'de> for BotCommandScope {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("default") => 0usize,
            Some("all_private_chats") => 1usize,
            Some("all_group_chats") => 2usize,
            Some("all_chat_administrators") => 3usize,
            Some("chat") => 4usize,
            Some("chat_administrators") => 5usize,
            Some("chat_member") => 6usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `BotCommandScope` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `BotCommandScope`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value(value)
                .map(BotCommandScope::BotCommandScopeDefault)
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value(value)
                .map(BotCommandScope::BotCommandScopeAllPrivateChats)
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value(value)
                .map(BotCommandScope::BotCommandScopeAllGroupChats)
                .map_err(serde::de::Error::custom),
            3 => serde_json::from_value(value)
                .map(BotCommandScope::BotCommandScopeAllChatAdministrators)
                .map_err(serde::de::Error::custom),
            4 => serde_json::from_value(value)
                .map(BotCommandScope::BotCommandScopeChat)
                .map_err(serde::de::Error::custom),
            5 => serde_json::from_value(value)
                .map(BotCommandScope::BotCommandScopeChatAdministrators)
                .map_err(serde::de::Error::custom),
            6 => serde_json::from_value(value)
                .map(BotCommandScope::BotCommandScopeChatMember)
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `ChatBoostSourcePremium`, `ChatBoostSourceGiftCode`, `ChatBoostSourceGiveaway` as documented under its own documentation page.
///
/// Dispatches deserialization by the `source` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ChatBoostSource {
    ChatBoostSourcePremium(Box<ChatBoostSourcePremium>),
    ChatBoostSourceGiftCode(Box<ChatBoostSourceGiftCode>),
    ChatBoostSourceGiveaway(Box<ChatBoostSourceGiveaway>),
}

impl<'de> serde::Deserialize<'de> for ChatBoostSource {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("source").and_then(serde_json::Value::as_str) {
            Some("premium") => 0usize,
            Some("gift_code") => 1usize,
            Some("giveaway") => 2usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `ChatBoostSource` variant tag `{other}` in field `source`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `source` for `ChatBoostSource`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value::<ChatBoostSourcePremium>(value)
                .map(|inner| ChatBoostSource::ChatBoostSourcePremium(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value::<ChatBoostSourceGiftCode>(value)
                .map(|inner| ChatBoostSource::ChatBoostSourceGiftCode(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value::<ChatBoostSourceGiveaway>(value)
                .map(|inner| ChatBoostSource::ChatBoostSourceGiveaway(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `ChatMemberOwner`, `ChatMemberAdministrator`, `ChatMemberMember`, `ChatMemberRestricted`, `ChatMemberLeft`, `ChatMemberBanned` as documented under its own documentation page.
///
/// Dispatches deserialization by the `status` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ChatMember {
    ChatMemberOwner(Box<ChatMemberOwner>),
    ChatMemberAdministrator(Box<ChatMemberAdministrator>),
    ChatMemberMember(Box<ChatMemberMember>),
    ChatMemberRestricted(Box<ChatMemberRestricted>),
    ChatMemberLeft(Box<ChatMemberLeft>),
    ChatMemberBanned(Box<ChatMemberBanned>),
}

impl<'de> serde::Deserialize<'de> for ChatMember {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("status").and_then(serde_json::Value::as_str) {
            Some("creator") => 0usize,
            Some("administrator") => 1usize,
            Some("member") => 2usize,
            Some("restricted") => 3usize,
            Some("left") => 4usize,
            Some("kicked") => 5usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `ChatMember` variant tag `{other}` in field `status`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `status` for `ChatMember`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value::<ChatMemberOwner>(value)
                .map(|inner| ChatMember::ChatMemberOwner(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value::<ChatMemberAdministrator>(value)
                .map(|inner| ChatMember::ChatMemberAdministrator(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value::<ChatMemberMember>(value)
                .map(|inner| ChatMember::ChatMemberMember(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            3 => serde_json::from_value::<ChatMemberRestricted>(value)
                .map(|inner| ChatMember::ChatMemberRestricted(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            4 => serde_json::from_value::<ChatMemberLeft>(value)
                .map(|inner| ChatMember::ChatMemberLeft(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            5 => serde_json::from_value::<ChatMemberBanned>(value)
                .map(|inner| ChatMember::ChatMemberBanned(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `InlineQueryResultCachedAudio`, `InlineQueryResultCachedDocument`, `InlineQueryResultCachedGif`, `InlineQueryResultCachedMpeg4Gif`, `InlineQueryResultCachedPhoto`, `InlineQueryResultCachedSticker`, `InlineQueryResultCachedVideo`, `InlineQueryResultCachedVoice`, `InlineQueryResultArticle`, `InlineQueryResultAudio`, `InlineQueryResultContact`, `InlineQueryResultGame`, `InlineQueryResultDocument`, `InlineQueryResultGif`, `InlineQueryResultLocation`, `InlineQueryResultMpeg4Gif`, `InlineQueryResultPhoto`, `InlineQueryResultVenue`, `InlineQueryResultVideo`, `InlineQueryResultVoice` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum InlineQueryResult {
    InlineQueryResultCachedAudio(Box<InlineQueryResultCachedAudio>),
    InlineQueryResultCachedDocument(Box<InlineQueryResultCachedDocument>),
    InlineQueryResultCachedGif(Box<InlineQueryResultCachedGif>),
    InlineQueryResultCachedMpeg4Gif(Box<InlineQueryResultCachedMpeg4Gif>),
    InlineQueryResultCachedPhoto(Box<InlineQueryResultCachedPhoto>),
    InlineQueryResultCachedSticker(InlineQueryResultCachedSticker),
    InlineQueryResultCachedVideo(Box<InlineQueryResultCachedVideo>),
    InlineQueryResultCachedVoice(Box<InlineQueryResultCachedVoice>),
    InlineQueryResultArticle(Box<InlineQueryResultArticle>),
    InlineQueryResultAudio(Box<InlineQueryResultAudio>),
    InlineQueryResultContact(Box<InlineQueryResultContact>),
    InlineQueryResultGame(InlineQueryResultGame),
    InlineQueryResultDocument(Box<InlineQueryResultDocument>),
    InlineQueryResultGif(Box<InlineQueryResultGif>),
    InlineQueryResultLocation(Box<InlineQueryResultLocation>),
    InlineQueryResultMpeg4Gif(Box<InlineQueryResultMpeg4Gif>),
    InlineQueryResultPhoto(Box<InlineQueryResultPhoto>),
    InlineQueryResultVenue(Box<InlineQueryResultVenue>),
    InlineQueryResultVideo(Box<InlineQueryResultVideo>),
    InlineQueryResultVoice(Box<InlineQueryResultVoice>),
}

impl<'de> serde::Deserialize<'de> for InlineQueryResult {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("audio") => {
                if value.get("audio_file_id").is_some() {
                    0usize
                } else {
                    9usize
                }
            }
            Some("document") => {
                if value.get("document_file_id").is_some() {
                    1usize
                } else {
                    12usize
                }
            }
            Some("gif") => {
                if value.get("gif_file_id").is_some() {
                    2usize
                } else {
                    13usize
                }
            }
            Some("mpeg4_gif") => {
                if value.get("mpeg4_file_id").is_some() {
                    3usize
                } else {
                    15usize
                }
            }
            Some("photo") => {
                if value.get("photo_file_id").is_some() {
                    4usize
                } else {
                    16usize
                }
            }
            Some("sticker") => 5usize,
            Some("video") => {
                if value.get("video_file_id").is_some() {
                    6usize
                } else {
                    18usize
                }
            }
            Some("voice") => {
                if value.get("voice_file_id").is_some() {
                    7usize
                } else {
                    19usize
                }
            }
            Some("article") => 8usize,
            Some("contact") => 10usize,
            Some("game") => 11usize,
            Some("location") => 14usize,
            Some("venue") => 17usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `InlineQueryResult` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `InlineQueryResult`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value::<InlineQueryResultCachedAudio>(value)
                .map(|inner| InlineQueryResult::InlineQueryResultCachedAudio(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value::<InlineQueryResultCachedDocument>(value)
                .map(|inner| InlineQueryResult::InlineQueryResultCachedDocument(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value::<InlineQueryResultCachedGif>(value)
                .map(|inner| InlineQueryResult::InlineQueryResultCachedGif(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            3 => serde_json::from_value::<InlineQueryResultCachedMpeg4Gif>(value)
                .map(|inner| InlineQueryResult::InlineQueryResultCachedMpeg4Gif(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            4 => serde_json::from_value::<InlineQueryResultCachedPhoto>(value)
                .map(|inner| InlineQueryResult::InlineQueryResultCachedPhoto(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            5 => serde_json::from_value(value)
                .map(InlineQueryResult::InlineQueryResultCachedSticker)
                .map_err(serde::de::Error::custom),
            6 => serde_json::from_value::<InlineQueryResultCachedVideo>(value)
                .map(|inner| InlineQueryResult::InlineQueryResultCachedVideo(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            7 => serde_json::from_value::<InlineQueryResultCachedVoice>(value)
                .map(|inner| InlineQueryResult::InlineQueryResultCachedVoice(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            8 => serde_json::from_value::<InlineQueryResultArticle>(value)
                .map(|inner| InlineQueryResult::InlineQueryResultArticle(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            9 => serde_json::from_value::<InlineQueryResultAudio>(value)
                .map(|inner| InlineQueryResult::InlineQueryResultAudio(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            10 => serde_json::from_value::<InlineQueryResultContact>(value)
                .map(|inner| InlineQueryResult::InlineQueryResultContact(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            11 => serde_json::from_value(value)
                .map(InlineQueryResult::InlineQueryResultGame)
                .map_err(serde::de::Error::custom),
            12 => serde_json::from_value::<InlineQueryResultDocument>(value)
                .map(|inner| InlineQueryResult::InlineQueryResultDocument(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            13 => serde_json::from_value::<InlineQueryResultGif>(value)
                .map(|inner| InlineQueryResult::InlineQueryResultGif(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            14 => serde_json::from_value::<InlineQueryResultLocation>(value)
                .map(|inner| InlineQueryResult::InlineQueryResultLocation(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            15 => serde_json::from_value::<InlineQueryResultMpeg4Gif>(value)
                .map(|inner| InlineQueryResult::InlineQueryResultMpeg4Gif(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            16 => serde_json::from_value::<InlineQueryResultPhoto>(value)
                .map(|inner| InlineQueryResult::InlineQueryResultPhoto(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            17 => serde_json::from_value::<InlineQueryResultVenue>(value)
                .map(|inner| InlineQueryResult::InlineQueryResultVenue(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            18 => serde_json::from_value::<InlineQueryResultVideo>(value)
                .map(|inner| InlineQueryResult::InlineQueryResultVideo(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            19 => serde_json::from_value::<InlineQueryResultVoice>(value)
                .map(|inner| InlineQueryResult::InlineQueryResultVoice(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `InputMediaAnimation`, `InputMediaAudio`, `InputMediaDocument`, `InputMediaLivePhoto`, `InputMediaPhoto`, `InputMediaVideo` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum InputMedia {
    InputMediaAnimation(Box<InputMediaAnimation>),
    InputMediaAudio(Box<InputMediaAudio>),
    InputMediaDocument(Box<InputMediaDocument>),
    InputMediaLivePhoto(Box<InputMediaLivePhoto>),
    InputMediaPhoto(Box<InputMediaPhoto>),
    InputMediaVideo(Box<InputMediaVideo>),
}

impl<'de> serde::Deserialize<'de> for InputMedia {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("animation") => 0usize,
            Some("audio") => 1usize,
            Some("document") => 2usize,
            Some("live_photo") => 3usize,
            Some("photo") => 4usize,
            Some("video") => 5usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `InputMedia` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `InputMedia`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value::<InputMediaAnimation>(value)
                .map(|inner| InputMedia::InputMediaAnimation(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value::<InputMediaAudio>(value)
                .map(|inner| InputMedia::InputMediaAudio(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value::<InputMediaDocument>(value)
                .map(|inner| InputMedia::InputMediaDocument(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            3 => serde_json::from_value::<InputMediaLivePhoto>(value)
                .map(|inner| InputMedia::InputMediaLivePhoto(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            4 => serde_json::from_value::<InputMediaPhoto>(value)
                .map(|inner| InputMedia::InputMediaPhoto(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            5 => serde_json::from_value::<InputMediaVideo>(value)
                .map(|inner| InputMedia::InputMediaVideo(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `InputTextMessageContent`, `InputRichMessageContent`, `InputVenueMessageContent`, `InputLocationMessageContent`, `InputContactMessageContent`, `InputInvoiceMessageContent` as documented under its own documentation page.
///
/// Decoding relies on JSON-shape disjointness between members
/// (`#[serde(untagged)]`); more-specific required-field supersets precede subsets.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum InputMessageContent {
    InputTextMessageContent(Box<InputTextMessageContent>),
    InputRichMessageContent(Box<InputRichMessageContent>),
    InputVenueMessageContent(Box<InputVenueMessageContent>),
    InputLocationMessageContent(InputLocationMessageContent),
    InputContactMessageContent(InputContactMessageContent),
    InputInvoiceMessageContent(Box<InputInvoiceMessageContent>),
}

/// Union of `InputPaidMediaLivePhoto`, `InputPaidMediaPhoto`, `InputPaidMediaVideo` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum InputPaidMedia {
    InputPaidMediaLivePhoto(InputPaidMediaLivePhoto),
    InputPaidMediaPhoto(InputPaidMediaPhoto),
    InputPaidMediaVideo(Box<InputPaidMediaVideo>),
}

impl<'de> serde::Deserialize<'de> for InputPaidMedia {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("live_photo") => 0usize,
            Some("photo") => 1usize,
            Some("video") => 2usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `InputPaidMedia` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `InputPaidMedia`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value(value)
                .map(InputPaidMedia::InputPaidMediaLivePhoto)
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value(value)
                .map(InputPaidMedia::InputPaidMediaPhoto)
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value::<InputPaidMediaVideo>(value)
                .map(|inner| InputPaidMedia::InputPaidMediaVideo(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `InputMediaAnimation`, `InputMediaAudio`, `InputMediaDocument`, `InputMediaLivePhoto`, `InputMediaLocation`, `InputMediaPhoto`, `InputMediaVenue`, `InputMediaVideo` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum InputPollMedia {
    InputMediaAnimation(Box<InputMediaAnimation>),
    InputMediaAudio(Box<InputMediaAudio>),
    InputMediaDocument(Box<InputMediaDocument>),
    InputMediaLivePhoto(Box<InputMediaLivePhoto>),
    InputMediaLocation(InputMediaLocation),
    InputMediaPhoto(Box<InputMediaPhoto>),
    InputMediaVenue(Box<InputMediaVenue>),
    InputMediaVideo(Box<InputMediaVideo>),
}

impl<'de> serde::Deserialize<'de> for InputPollMedia {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("animation") => 0usize,
            Some("audio") => 1usize,
            Some("document") => 2usize,
            Some("live_photo") => 3usize,
            Some("location") => 4usize,
            Some("photo") => 5usize,
            Some("venue") => 6usize,
            Some("video") => 7usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `InputPollMedia` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `InputPollMedia`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value::<InputMediaAnimation>(value)
                .map(|inner| InputPollMedia::InputMediaAnimation(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value::<InputMediaAudio>(value)
                .map(|inner| InputPollMedia::InputMediaAudio(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value::<InputMediaDocument>(value)
                .map(|inner| InputPollMedia::InputMediaDocument(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            3 => serde_json::from_value::<InputMediaLivePhoto>(value)
                .map(|inner| InputPollMedia::InputMediaLivePhoto(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            4 => serde_json::from_value(value)
                .map(InputPollMedia::InputMediaLocation)
                .map_err(serde::de::Error::custom),
            5 => serde_json::from_value::<InputMediaPhoto>(value)
                .map(|inner| InputPollMedia::InputMediaPhoto(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            6 => serde_json::from_value::<InputMediaVenue>(value)
                .map(|inner| InputPollMedia::InputMediaVenue(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            7 => serde_json::from_value::<InputMediaVideo>(value)
                .map(|inner| InputPollMedia::InputMediaVideo(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `InputMediaAnimation`, `InputMediaLink`, `InputMediaLivePhoto`, `InputMediaLocation`, `InputMediaPhoto`, `InputMediaSticker`, `InputMediaVenue`, `InputMediaVideo` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum InputPollOptionMedia {
    InputMediaAnimation(Box<InputMediaAnimation>),
    InputMediaLink(InputMediaLink),
    InputMediaLivePhoto(Box<InputMediaLivePhoto>),
    InputMediaLocation(InputMediaLocation),
    InputMediaPhoto(Box<InputMediaPhoto>),
    InputMediaSticker(InputMediaSticker),
    InputMediaVenue(Box<InputMediaVenue>),
    InputMediaVideo(Box<InputMediaVideo>),
}

impl<'de> serde::Deserialize<'de> for InputPollOptionMedia {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("animation") => 0usize,
            Some("link") => 1usize,
            Some("live_photo") => 2usize,
            Some("location") => 3usize,
            Some("photo") => 4usize,
            Some("sticker") => 5usize,
            Some("venue") => 6usize,
            Some("video") => 7usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `InputPollOptionMedia` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `InputPollOptionMedia`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value::<InputMediaAnimation>(value)
                .map(|inner| InputPollOptionMedia::InputMediaAnimation(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value(value)
                .map(InputPollOptionMedia::InputMediaLink)
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value::<InputMediaLivePhoto>(value)
                .map(|inner| InputPollOptionMedia::InputMediaLivePhoto(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            3 => serde_json::from_value(value)
                .map(InputPollOptionMedia::InputMediaLocation)
                .map_err(serde::de::Error::custom),
            4 => serde_json::from_value::<InputMediaPhoto>(value)
                .map(|inner| InputPollOptionMedia::InputMediaPhoto(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            5 => serde_json::from_value(value)
                .map(InputPollOptionMedia::InputMediaSticker)
                .map_err(serde::de::Error::custom),
            6 => serde_json::from_value::<InputMediaVenue>(value)
                .map(|inner| InputPollOptionMedia::InputMediaVenue(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            7 => serde_json::from_value::<InputMediaVideo>(value)
                .map(|inner| InputPollOptionMedia::InputMediaVideo(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `InputProfilePhotoStatic`, `InputProfilePhotoAnimated` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum InputProfilePhoto {
    InputProfilePhotoStatic(InputProfilePhotoStatic),
    InputProfilePhotoAnimated(InputProfilePhotoAnimated),
}

impl<'de> serde::Deserialize<'de> for InputProfilePhoto {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("static") => 0usize,
            Some("animated") => 1usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `InputProfilePhoto` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `InputProfilePhoto`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value(value)
                .map(InputProfilePhoto::InputProfilePhotoStatic)
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value(value)
                .map(InputProfilePhoto::InputProfilePhotoAnimated)
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `InputRichBlockParagraph`, `InputRichBlockSectionHeading`, `InputRichBlockPreformatted`, `InputRichBlockFooter`, `InputRichBlockDivider`, `InputRichBlockMathematicalExpression`, `InputRichBlockAnchor`, `InputRichBlockList`, `InputRichBlockBlockQuotation`, `InputRichBlockExpandableBlockQuotation`, `InputRichBlockPullQuotation`, `InputRichBlockCollage`, `InputRichBlockSlideshow`, `InputRichBlockTable`, `InputRichBlockDetails`, `InputRichBlockMap`, `InputRichBlockButtons`, `InputRichBlockAnimation`, `InputRichBlockAudio`, `InputRichBlockDocument`, `InputRichBlockPhoto`, `InputRichBlockVideo`, `InputRichBlockVoiceNote`, `InputRichBlockThinking` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum InputRichBlock {
    InputRichBlockParagraph(InputRichBlockParagraph),
    InputRichBlockSectionHeading(InputRichBlockSectionHeading),
    InputRichBlockPreformatted(InputRichBlockPreformatted),
    InputRichBlockFooter(InputRichBlockFooter),
    InputRichBlockDivider(InputRichBlockDivider),
    InputRichBlockMathematicalExpression(InputRichBlockMathematicalExpression),
    InputRichBlockAnchor(InputRichBlockAnchor),
    InputRichBlockList(InputRichBlockList),
    InputRichBlockBlockQuotation(InputRichBlockBlockQuotation),
    InputRichBlockExpandableBlockQuotation(InputRichBlockExpandableBlockQuotation),
    InputRichBlockPullQuotation(InputRichBlockPullQuotation),
    InputRichBlockCollage(InputRichBlockCollage),
    InputRichBlockSlideshow(InputRichBlockSlideshow),
    InputRichBlockTable(InputRichBlockTable),
    InputRichBlockDetails(InputRichBlockDetails),
    InputRichBlockMap(Box<InputRichBlockMap>),
    InputRichBlockButtons(InputRichBlockButtons),
    InputRichBlockAnimation(Box<InputRichBlockAnimation>),
    InputRichBlockAudio(Box<InputRichBlockAudio>),
    InputRichBlockDocument(Box<InputRichBlockDocument>),
    InputRichBlockPhoto(Box<InputRichBlockPhoto>),
    InputRichBlockVideo(Box<InputRichBlockVideo>),
    InputRichBlockVoiceNote(Box<InputRichBlockVoiceNote>),
    InputRichBlockThinking(InputRichBlockThinking),
}

impl<'de> serde::Deserialize<'de> for InputRichBlock {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("paragraph") => 0usize,
            Some("heading") => 1usize,
            Some("pre") => 2usize,
            Some("footer") => 3usize,
            Some("divider") => 4usize,
            Some("mathematical_expression") => 5usize,
            Some("anchor") => 6usize,
            Some("list") => 7usize,
            Some("blockquote") => 8usize,
            Some("expandable_blockquote") => 9usize,
            Some("pullquote") => 10usize,
            Some("collage") => 11usize,
            Some("slideshow") => 12usize,
            Some("table") => 13usize,
            Some("details") => 14usize,
            Some("map") => 15usize,
            Some("buttons") => 16usize,
            Some("animation") => 17usize,
            Some("audio") => 18usize,
            Some("document") => 19usize,
            Some("photo") => 20usize,
            Some("video") => 21usize,
            Some("voice_note") => 22usize,
            Some("thinking") => 23usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `InputRichBlock` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `InputRichBlock`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value(value)
                .map(InputRichBlock::InputRichBlockParagraph)
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value(value)
                .map(InputRichBlock::InputRichBlockSectionHeading)
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value(value)
                .map(InputRichBlock::InputRichBlockPreformatted)
                .map_err(serde::de::Error::custom),
            3 => serde_json::from_value(value)
                .map(InputRichBlock::InputRichBlockFooter)
                .map_err(serde::de::Error::custom),
            4 => serde_json::from_value(value)
                .map(InputRichBlock::InputRichBlockDivider)
                .map_err(serde::de::Error::custom),
            5 => serde_json::from_value(value)
                .map(InputRichBlock::InputRichBlockMathematicalExpression)
                .map_err(serde::de::Error::custom),
            6 => serde_json::from_value(value)
                .map(InputRichBlock::InputRichBlockAnchor)
                .map_err(serde::de::Error::custom),
            7 => serde_json::from_value(value)
                .map(InputRichBlock::InputRichBlockList)
                .map_err(serde::de::Error::custom),
            8 => serde_json::from_value(value)
                .map(InputRichBlock::InputRichBlockBlockQuotation)
                .map_err(serde::de::Error::custom),
            9 => serde_json::from_value(value)
                .map(InputRichBlock::InputRichBlockExpandableBlockQuotation)
                .map_err(serde::de::Error::custom),
            10 => serde_json::from_value(value)
                .map(InputRichBlock::InputRichBlockPullQuotation)
                .map_err(serde::de::Error::custom),
            11 => serde_json::from_value(value)
                .map(InputRichBlock::InputRichBlockCollage)
                .map_err(serde::de::Error::custom),
            12 => serde_json::from_value(value)
                .map(InputRichBlock::InputRichBlockSlideshow)
                .map_err(serde::de::Error::custom),
            13 => serde_json::from_value(value)
                .map(InputRichBlock::InputRichBlockTable)
                .map_err(serde::de::Error::custom),
            14 => serde_json::from_value(value)
                .map(InputRichBlock::InputRichBlockDetails)
                .map_err(serde::de::Error::custom),
            15 => serde_json::from_value::<InputRichBlockMap>(value)
                .map(|inner| InputRichBlock::InputRichBlockMap(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            16 => serde_json::from_value(value)
                .map(InputRichBlock::InputRichBlockButtons)
                .map_err(serde::de::Error::custom),
            17 => serde_json::from_value::<InputRichBlockAnimation>(value)
                .map(|inner| InputRichBlock::InputRichBlockAnimation(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            18 => serde_json::from_value::<InputRichBlockAudio>(value)
                .map(|inner| InputRichBlock::InputRichBlockAudio(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            19 => serde_json::from_value::<InputRichBlockDocument>(value)
                .map(|inner| InputRichBlock::InputRichBlockDocument(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            20 => serde_json::from_value::<InputRichBlockPhoto>(value)
                .map(|inner| InputRichBlock::InputRichBlockPhoto(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            21 => serde_json::from_value::<InputRichBlockVideo>(value)
                .map(|inner| InputRichBlock::InputRichBlockVideo(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            22 => serde_json::from_value::<InputRichBlockVoiceNote>(value)
                .map(|inner| InputRichBlock::InputRichBlockVoiceNote(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            23 => serde_json::from_value(value)
                .map(InputRichBlock::InputRichBlockThinking)
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `InputStoryContentPhoto`, `InputStoryContentVideo` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum InputStoryContent {
    InputStoryContentPhoto(InputStoryContentPhoto),
    InputStoryContentVideo(InputStoryContentVideo),
}

impl<'de> serde::Deserialize<'de> for InputStoryContent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("photo") => 0usize,
            Some("video") => 1usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `InputStoryContent` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `InputStoryContent`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value(value)
                .map(InputStoryContent::InputStoryContentPhoto)
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value(value)
                .map(InputStoryContent::InputStoryContentVideo)
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `Message`, `InaccessibleMessage` as documented under its own documentation page.
///
/// Dispatches deserialization by the `date` discriminator value.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum MaybeInaccessibleMessage {
    Message(Box<Message>),
    InaccessibleMessage(Box<InaccessibleMessage>),
}

impl<'de> serde::Deserialize<'de> for MaybeInaccessibleMessage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let disc = value.get("date").and_then(serde_json::Value::as_i64);
        if disc == Some(0) {
            return serde_json::from_value::<InaccessibleMessage>(value)
                .map(|inner| MaybeInaccessibleMessage::InaccessibleMessage(Box::new(inner)))
                .map_err(serde::de::Error::custom);
        }
        serde_json::from_value::<Message>(value)
            .map(|inner| MaybeInaccessibleMessage::Message(Box::new(inner)))
            .map_err(serde::de::Error::custom)
    }
}

/// Union of `MenuButtonCommands`, `MenuButtonWebApp`, `MenuButtonDefault` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum MenuButton {
    MenuButtonCommands(MenuButtonCommands),
    MenuButtonWebApp(MenuButtonWebApp),
    MenuButtonDefault(MenuButtonDefault),
}

impl<'de> serde::Deserialize<'de> for MenuButton {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("commands") => 0usize,
            Some("web_app") => 1usize,
            Some("default") => 2usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `MenuButton` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `MenuButton`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value(value)
                .map(MenuButton::MenuButtonCommands)
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value(value)
                .map(MenuButton::MenuButtonWebApp)
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value(value)
                .map(MenuButton::MenuButtonDefault)
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `MessageOriginUser`, `MessageOriginHiddenUser`, `MessageOriginChat`, `MessageOriginChannel` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum MessageOrigin {
    MessageOriginUser(Box<MessageOriginUser>),
    MessageOriginHiddenUser(MessageOriginHiddenUser),
    MessageOriginChat(Box<MessageOriginChat>),
    MessageOriginChannel(Box<MessageOriginChannel>),
}

impl<'de> serde::Deserialize<'de> for MessageOrigin {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("user") => 0usize,
            Some("hidden_user") => 1usize,
            Some("chat") => 2usize,
            Some("channel") => 3usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `MessageOrigin` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `MessageOrigin`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value::<MessageOriginUser>(value)
                .map(|inner| MessageOrigin::MessageOriginUser(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value(value)
                .map(MessageOrigin::MessageOriginHiddenUser)
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value::<MessageOriginChat>(value)
                .map(|inner| MessageOrigin::MessageOriginChat(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            3 => serde_json::from_value::<MessageOriginChannel>(value)
                .map(|inner| MessageOrigin::MessageOriginChannel(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `OwnedGiftRegular`, `OwnedGiftUnique` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum OwnedGift {
    OwnedGiftRegular(Box<OwnedGiftRegular>),
    OwnedGiftUnique(Box<OwnedGiftUnique>),
}

impl<'de> serde::Deserialize<'de> for OwnedGift {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("regular") => 0usize,
            Some("unique") => 1usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `OwnedGift` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `OwnedGift`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value::<OwnedGiftRegular>(value)
                .map(|inner| OwnedGift::OwnedGiftRegular(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value::<OwnedGiftUnique>(value)
                .map(|inner| OwnedGift::OwnedGiftUnique(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `PaidMediaLivePhoto`, `PaidMediaPhoto`, `PaidMediaPreview`, `PaidMediaVideo` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PaidMedia {
    PaidMediaLivePhoto(Box<PaidMediaLivePhoto>),
    PaidMediaPhoto(PaidMediaPhoto),
    PaidMediaPreview(PaidMediaPreview),
    PaidMediaVideo(Box<PaidMediaVideo>),
}

impl<'de> serde::Deserialize<'de> for PaidMedia {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("live_photo") => 0usize,
            Some("photo") => 1usize,
            Some("preview") => 2usize,
            Some("video") => 3usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `PaidMedia` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `PaidMedia`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value::<PaidMediaLivePhoto>(value)
                .map(|inner| PaidMedia::PaidMediaLivePhoto(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value(value)
                .map(PaidMedia::PaidMediaPhoto)
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value(value)
                .map(PaidMedia::PaidMediaPreview)
                .map_err(serde::de::Error::custom),
            3 => serde_json::from_value::<PaidMediaVideo>(value)
                .map(|inner| PaidMedia::PaidMediaVideo(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `PassportElementErrorDataField`, `PassportElementErrorFrontSide`, `PassportElementErrorReverseSide`, `PassportElementErrorSelfie`, `PassportElementErrorFile`, `PassportElementErrorFiles`, `PassportElementErrorTranslationFile`, `PassportElementErrorTranslationFiles`, `PassportElementErrorUnspecified` as documented under its own documentation page.
///
/// Dispatches deserialization by the `source` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PassportElementError {
    PassportElementErrorDataField(PassportElementErrorDataField),
    PassportElementErrorFrontSide(PassportElementErrorFrontSide),
    PassportElementErrorReverseSide(PassportElementErrorReverseSide),
    PassportElementErrorSelfie(PassportElementErrorSelfie),
    PassportElementErrorFile(PassportElementErrorFile),
    PassportElementErrorFiles(PassportElementErrorFiles),
    PassportElementErrorTranslationFile(PassportElementErrorTranslationFile),
    PassportElementErrorTranslationFiles(PassportElementErrorTranslationFiles),
    PassportElementErrorUnspecified(PassportElementErrorUnspecified),
}

impl<'de> serde::Deserialize<'de> for PassportElementError {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("source").and_then(serde_json::Value::as_str) {
            Some("data") => 0usize,
            Some("front_side") => 1usize,
            Some("reverse_side") => 2usize,
            Some("selfie") => 3usize,
            Some("file") => 4usize,
            Some("files") => 5usize,
            Some("translation_file") => 6usize,
            Some("translation_files") => 7usize,
            Some("unspecified") => 8usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `PassportElementError` variant tag `{other}` in field `source`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `source` for `PassportElementError`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value(value)
                .map(PassportElementError::PassportElementErrorDataField)
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value(value)
                .map(PassportElementError::PassportElementErrorFrontSide)
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value(value)
                .map(PassportElementError::PassportElementErrorReverseSide)
                .map_err(serde::de::Error::custom),
            3 => serde_json::from_value(value)
                .map(PassportElementError::PassportElementErrorSelfie)
                .map_err(serde::de::Error::custom),
            4 => serde_json::from_value(value)
                .map(PassportElementError::PassportElementErrorFile)
                .map_err(serde::de::Error::custom),
            5 => serde_json::from_value(value)
                .map(PassportElementError::PassportElementErrorFiles)
                .map_err(serde::de::Error::custom),
            6 => serde_json::from_value(value)
                .map(PassportElementError::PassportElementErrorTranslationFile)
                .map_err(serde::de::Error::custom),
            7 => serde_json::from_value(value)
                .map(PassportElementError::PassportElementErrorTranslationFiles)
                .map_err(serde::de::Error::custom),
            8 => serde_json::from_value(value)
                .map(PassportElementError::PassportElementErrorUnspecified)
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `ReactionTypeEmoji`, `ReactionTypeCustomEmoji`, `ReactionTypePaid` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ReactionType {
    ReactionTypeEmoji(ReactionTypeEmoji),
    ReactionTypeCustomEmoji(ReactionTypeCustomEmoji),
    ReactionTypePaid(ReactionTypePaid),
}

impl<'de> serde::Deserialize<'de> for ReactionType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("emoji") => 0usize,
            Some("custom_emoji") => 1usize,
            Some("paid") => 2usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `ReactionType` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `ReactionType`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value(value)
                .map(ReactionType::ReactionTypeEmoji)
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value(value)
                .map(ReactionType::ReactionTypeCustomEmoji)
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value(value)
                .map(ReactionType::ReactionTypePaid)
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `RevenueWithdrawalStatePending`, `RevenueWithdrawalStateSucceeded`, `RevenueWithdrawalStateFailed` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum RevenueWithdrawalState {
    RevenueWithdrawalStatePending(RevenueWithdrawalStatePending),
    RevenueWithdrawalStateSucceeded(RevenueWithdrawalStateSucceeded),
    RevenueWithdrawalStateFailed(RevenueWithdrawalStateFailed),
}

impl<'de> serde::Deserialize<'de> for RevenueWithdrawalState {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("pending") => 0usize,
            Some("succeeded") => 1usize,
            Some("failed") => 2usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `RevenueWithdrawalState` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `RevenueWithdrawalState`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value(value)
                .map(RevenueWithdrawalState::RevenueWithdrawalStatePending)
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value(value)
                .map(RevenueWithdrawalState::RevenueWithdrawalStateSucceeded)
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value(value)
                .map(RevenueWithdrawalState::RevenueWithdrawalStateFailed)
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `RichBlockParagraph`, `RichBlockSectionHeading`, `RichBlockPreformatted`, `RichBlockFooter`, `RichBlockDivider`, `RichBlockMathematicalExpression`, `RichBlockAnchor`, `RichBlockList`, `RichBlockBlockQuotation`, `RichBlockExpandableBlockQuotation`, `RichBlockPullQuotation`, `RichBlockCollage`, `RichBlockSlideshow`, `RichBlockTable`, `RichBlockDetails`, `RichBlockMap`, `RichBlockButtons`, `RichBlockAnimation`, `RichBlockAudio`, `RichBlockDocument`, `RichBlockPhoto`, `RichBlockVideo`, `RichBlockVoiceNote`, `RichBlockThinking` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum RichBlock {
    RichBlockParagraph(RichBlockParagraph),
    RichBlockSectionHeading(RichBlockSectionHeading),
    RichBlockPreformatted(RichBlockPreformatted),
    RichBlockFooter(RichBlockFooter),
    RichBlockDivider(RichBlockDivider),
    RichBlockMathematicalExpression(RichBlockMathematicalExpression),
    RichBlockAnchor(RichBlockAnchor),
    RichBlockList(RichBlockList),
    RichBlockBlockQuotation(RichBlockBlockQuotation),
    RichBlockExpandableBlockQuotation(RichBlockExpandableBlockQuotation),
    RichBlockPullQuotation(RichBlockPullQuotation),
    RichBlockCollage(RichBlockCollage),
    RichBlockSlideshow(RichBlockSlideshow),
    RichBlockTable(RichBlockTable),
    RichBlockDetails(RichBlockDetails),
    RichBlockMap(Box<RichBlockMap>),
    RichBlockButtons(RichBlockButtons),
    RichBlockAnimation(Box<RichBlockAnimation>),
    RichBlockAudio(Box<RichBlockAudio>),
    RichBlockDocument(Box<RichBlockDocument>),
    RichBlockPhoto(RichBlockPhoto),
    RichBlockVideo(Box<RichBlockVideo>),
    RichBlockVoiceNote(Box<RichBlockVoiceNote>),
    RichBlockThinking(RichBlockThinking),
}

impl<'de> serde::Deserialize<'de> for RichBlock {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("paragraph") => 0usize,
            Some("heading") => 1usize,
            Some("pre") => 2usize,
            Some("footer") => 3usize,
            Some("divider") => 4usize,
            Some("mathematical_expression") => 5usize,
            Some("anchor") => 6usize,
            Some("list") => 7usize,
            Some("blockquote") => 8usize,
            Some("expandable_blockquote") => 9usize,
            Some("pullquote") => 10usize,
            Some("collage") => 11usize,
            Some("slideshow") => 12usize,
            Some("table") => 13usize,
            Some("details") => 14usize,
            Some("map") => 15usize,
            Some("buttons") => 16usize,
            Some("animation") => 17usize,
            Some("audio") => 18usize,
            Some("document") => 19usize,
            Some("photo") => 20usize,
            Some("video") => 21usize,
            Some("voice_note") => 22usize,
            Some("thinking") => 23usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `RichBlock` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `RichBlock`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value(value)
                .map(RichBlock::RichBlockParagraph)
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value(value)
                .map(RichBlock::RichBlockSectionHeading)
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value(value)
                .map(RichBlock::RichBlockPreformatted)
                .map_err(serde::de::Error::custom),
            3 => serde_json::from_value(value)
                .map(RichBlock::RichBlockFooter)
                .map_err(serde::de::Error::custom),
            4 => serde_json::from_value(value)
                .map(RichBlock::RichBlockDivider)
                .map_err(serde::de::Error::custom),
            5 => serde_json::from_value(value)
                .map(RichBlock::RichBlockMathematicalExpression)
                .map_err(serde::de::Error::custom),
            6 => serde_json::from_value(value)
                .map(RichBlock::RichBlockAnchor)
                .map_err(serde::de::Error::custom),
            7 => serde_json::from_value(value)
                .map(RichBlock::RichBlockList)
                .map_err(serde::de::Error::custom),
            8 => serde_json::from_value(value)
                .map(RichBlock::RichBlockBlockQuotation)
                .map_err(serde::de::Error::custom),
            9 => serde_json::from_value(value)
                .map(RichBlock::RichBlockExpandableBlockQuotation)
                .map_err(serde::de::Error::custom),
            10 => serde_json::from_value(value)
                .map(RichBlock::RichBlockPullQuotation)
                .map_err(serde::de::Error::custom),
            11 => serde_json::from_value(value)
                .map(RichBlock::RichBlockCollage)
                .map_err(serde::de::Error::custom),
            12 => serde_json::from_value(value)
                .map(RichBlock::RichBlockSlideshow)
                .map_err(serde::de::Error::custom),
            13 => serde_json::from_value(value)
                .map(RichBlock::RichBlockTable)
                .map_err(serde::de::Error::custom),
            14 => serde_json::from_value(value)
                .map(RichBlock::RichBlockDetails)
                .map_err(serde::de::Error::custom),
            15 => serde_json::from_value::<RichBlockMap>(value)
                .map(|inner| RichBlock::RichBlockMap(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            16 => serde_json::from_value(value)
                .map(RichBlock::RichBlockButtons)
                .map_err(serde::de::Error::custom),
            17 => serde_json::from_value::<RichBlockAnimation>(value)
                .map(|inner| RichBlock::RichBlockAnimation(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            18 => serde_json::from_value::<RichBlockAudio>(value)
                .map(|inner| RichBlock::RichBlockAudio(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            19 => serde_json::from_value::<RichBlockDocument>(value)
                .map(|inner| RichBlock::RichBlockDocument(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            20 => serde_json::from_value(value)
                .map(RichBlock::RichBlockPhoto)
                .map_err(serde::de::Error::custom),
            21 => serde_json::from_value::<RichBlockVideo>(value)
                .map(|inner| RichBlock::RichBlockVideo(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            22 => serde_json::from_value::<RichBlockVoiceNote>(value)
                .map(|inner| RichBlock::RichBlockVoiceNote(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            23 => serde_json::from_value(value)
                .map(RichBlock::RichBlockThinking)
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `RichTextBold`, `RichTextItalic`, `RichTextUnderline`, `RichTextStrikethrough`, `RichTextSpoiler`, `RichTextDateTime`, `RichTextTextMention`, `RichTextSubscript`, `RichTextSuperscript`, `RichTextMarked`, `RichTextCode`, `RichTextCustomEmoji`, `RichTextMathematicalExpression`, `RichTextUrl`, `RichTextEmailAddress`, `RichTextPhoneNumber`, `RichTextBankCardNumber`, `RichTextMention`, `RichTextHashtag`, `RichTextCashtag`, `RichTextBotCommand`, `RichTextButton`, `RichTextAnchor`, `RichTextAnchorLink`, `RichTextReference`, `RichTextReferenceLink` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum RichText {
    RichTextBold(RichTextBold),
    RichTextItalic(RichTextItalic),
    RichTextUnderline(RichTextUnderline),
    RichTextStrikethrough(RichTextStrikethrough),
    RichTextSpoiler(RichTextSpoiler),
    RichTextDateTime(RichTextDateTime),
    RichTextTextMention(Box<RichTextTextMention>),
    RichTextSubscript(RichTextSubscript),
    RichTextSuperscript(RichTextSuperscript),
    RichTextMarked(RichTextMarked),
    RichTextCode(RichTextCode),
    RichTextCustomEmoji(RichTextCustomEmoji),
    RichTextMathematicalExpression(RichTextMathematicalExpression),
    RichTextUrl(RichTextUrl),
    RichTextEmailAddress(RichTextEmailAddress),
    RichTextPhoneNumber(RichTextPhoneNumber),
    RichTextBankCardNumber(RichTextBankCardNumber),
    RichTextMention(RichTextMention),
    RichTextHashtag(RichTextHashtag),
    RichTextCashtag(RichTextCashtag),
    RichTextBotCommand(RichTextBotCommand),
    RichTextButton(Box<RichTextButton>),
    RichTextAnchor(RichTextAnchor),
    RichTextAnchorLink(RichTextAnchorLink),
    RichTextReference(RichTextReference),
    RichTextReferenceLink(RichTextReferenceLink),
}

impl<'de> serde::Deserialize<'de> for RichText {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("bold") => 0usize,
            Some("italic") => 1usize,
            Some("underline") => 2usize,
            Some("strikethrough") => 3usize,
            Some("spoiler") => 4usize,
            Some("date_time") => 5usize,
            Some("text_mention") => 6usize,
            Some("subscript") => 7usize,
            Some("superscript") => 8usize,
            Some("marked") => 9usize,
            Some("code") => 10usize,
            Some("custom_emoji") => 11usize,
            Some("mathematical_expression") => 12usize,
            Some("url") => 13usize,
            Some("email_address") => 14usize,
            Some("phone_number") => 15usize,
            Some("bank_card_number") => 16usize,
            Some("mention") => 17usize,
            Some("hashtag") => 18usize,
            Some("cashtag") => 19usize,
            Some("bot_command") => 20usize,
            Some("button") => 21usize,
            Some("anchor") => 22usize,
            Some("anchor_link") => 23usize,
            Some("reference") => 24usize,
            Some("reference_link") => 25usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `RichText` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `RichText`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value(value)
                .map(RichText::RichTextBold)
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value(value)
                .map(RichText::RichTextItalic)
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value(value)
                .map(RichText::RichTextUnderline)
                .map_err(serde::de::Error::custom),
            3 => serde_json::from_value(value)
                .map(RichText::RichTextStrikethrough)
                .map_err(serde::de::Error::custom),
            4 => serde_json::from_value(value)
                .map(RichText::RichTextSpoiler)
                .map_err(serde::de::Error::custom),
            5 => serde_json::from_value(value)
                .map(RichText::RichTextDateTime)
                .map_err(serde::de::Error::custom),
            6 => serde_json::from_value::<RichTextTextMention>(value)
                .map(|inner| RichText::RichTextTextMention(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            7 => serde_json::from_value(value)
                .map(RichText::RichTextSubscript)
                .map_err(serde::de::Error::custom),
            8 => serde_json::from_value(value)
                .map(RichText::RichTextSuperscript)
                .map_err(serde::de::Error::custom),
            9 => serde_json::from_value(value)
                .map(RichText::RichTextMarked)
                .map_err(serde::de::Error::custom),
            10 => serde_json::from_value(value)
                .map(RichText::RichTextCode)
                .map_err(serde::de::Error::custom),
            11 => serde_json::from_value(value)
                .map(RichText::RichTextCustomEmoji)
                .map_err(serde::de::Error::custom),
            12 => serde_json::from_value(value)
                .map(RichText::RichTextMathematicalExpression)
                .map_err(serde::de::Error::custom),
            13 => serde_json::from_value(value)
                .map(RichText::RichTextUrl)
                .map_err(serde::de::Error::custom),
            14 => serde_json::from_value(value)
                .map(RichText::RichTextEmailAddress)
                .map_err(serde::de::Error::custom),
            15 => serde_json::from_value(value)
                .map(RichText::RichTextPhoneNumber)
                .map_err(serde::de::Error::custom),
            16 => serde_json::from_value(value)
                .map(RichText::RichTextBankCardNumber)
                .map_err(serde::de::Error::custom),
            17 => serde_json::from_value(value)
                .map(RichText::RichTextMention)
                .map_err(serde::de::Error::custom),
            18 => serde_json::from_value(value)
                .map(RichText::RichTextHashtag)
                .map_err(serde::de::Error::custom),
            19 => serde_json::from_value(value)
                .map(RichText::RichTextCashtag)
                .map_err(serde::de::Error::custom),
            20 => serde_json::from_value(value)
                .map(RichText::RichTextBotCommand)
                .map_err(serde::de::Error::custom),
            21 => serde_json::from_value::<RichTextButton>(value)
                .map(|inner| RichText::RichTextButton(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            22 => serde_json::from_value(value)
                .map(RichText::RichTextAnchor)
                .map_err(serde::de::Error::custom),
            23 => serde_json::from_value(value)
                .map(RichText::RichTextAnchorLink)
                .map_err(serde::de::Error::custom),
            24 => serde_json::from_value(value)
                .map(RichText::RichTextReference)
                .map_err(serde::de::Error::custom),
            25 => serde_json::from_value(value)
                .map(RichText::RichTextReferenceLink)
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `StoryAreaTypeLocation`, `StoryAreaTypeSuggestedReaction`, `StoryAreaTypeLink`, `StoryAreaTypeWeather`, `StoryAreaTypeUniqueGift` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum StoryAreaType {
    StoryAreaTypeLocation(Box<StoryAreaTypeLocation>),
    StoryAreaTypeSuggestedReaction(StoryAreaTypeSuggestedReaction),
    StoryAreaTypeLink(StoryAreaTypeLink),
    StoryAreaTypeWeather(StoryAreaTypeWeather),
    StoryAreaTypeUniqueGift(StoryAreaTypeUniqueGift),
}

impl<'de> serde::Deserialize<'de> for StoryAreaType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("location") => 0usize,
            Some("suggested_reaction") => 1usize,
            Some("link") => 2usize,
            Some("weather") => 3usize,
            Some("unique_gift") => 4usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `StoryAreaType` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `StoryAreaType`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value::<StoryAreaTypeLocation>(value)
                .map(|inner| StoryAreaType::StoryAreaTypeLocation(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value(value)
                .map(StoryAreaType::StoryAreaTypeSuggestedReaction)
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value(value)
                .map(StoryAreaType::StoryAreaTypeLink)
                .map_err(serde::de::Error::custom),
            3 => serde_json::from_value(value)
                .map(StoryAreaType::StoryAreaTypeWeather)
                .map_err(serde::de::Error::custom),
            4 => serde_json::from_value(value)
                .map(StoryAreaType::StoryAreaTypeUniqueGift)
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `TransactionPartnerUser`, `TransactionPartnerChat`, `TransactionPartnerAffiliateProgram`, `TransactionPartnerFragment`, `TransactionPartnerTelegramAds`, `TransactionPartnerTelegramApi`, `TransactionPartnerOther` as documented under its own documentation page.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum TransactionPartner {
    TransactionPartnerUser(Box<TransactionPartnerUser>),
    TransactionPartnerChat(Box<TransactionPartnerChat>),
    TransactionPartnerAffiliateProgram(Box<TransactionPartnerAffiliateProgram>),
    TransactionPartnerFragment(TransactionPartnerFragment),
    TransactionPartnerTelegramAds(TransactionPartnerTelegramAds),
    TransactionPartnerTelegramApi(TransactionPartnerTelegramApi),
    TransactionPartnerOther(TransactionPartnerOther),
}

impl<'de> serde::Deserialize<'de> for TransactionPartner {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("user") => 0usize,
            Some("chat") => 1usize,
            Some("affiliate_program") => 2usize,
            Some("fragment") => 3usize,
            Some("telegram_ads") => 4usize,
            Some("telegram_api") => 5usize,
            Some("other") => 6usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `TransactionPartner` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `TransactionPartner`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value::<TransactionPartnerUser>(value)
                .map(|inner| TransactionPartner::TransactionPartnerUser(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value::<TransactionPartnerChat>(value)
                .map(|inner| TransactionPartner::TransactionPartnerChat(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value::<TransactionPartnerAffiliateProgram>(value)
                .map(|inner| {
                    TransactionPartner::TransactionPartnerAffiliateProgram(Box::new(inner))
                })
                .map_err(serde::de::Error::custom),
            3 => serde_json::from_value(value)
                .map(TransactionPartner::TransactionPartnerFragment)
                .map_err(serde::de::Error::custom),
            4 => serde_json::from_value(value)
                .map(TransactionPartner::TransactionPartnerTelegramAds)
                .map_err(serde::de::Error::custom),
            5 => serde_json::from_value(value)
                .map(TransactionPartner::TransactionPartnerTelegramApi)
                .map_err(serde::de::Error::custom),
            6 => serde_json::from_value(value)
                .map(TransactionPartner::TransactionPartnerOther)
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `InputMediaAnimation`, `InputMediaAudio`, `InputMediaDocument`, `InputMediaPhoto`, `InputMediaVideo`, `InputMediaVoiceNote` as documented by a composite field or return expression.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum InputMediaAnimationUnion {
    InputMediaAnimation(Box<InputMediaAnimation>),
    InputMediaAudio(Box<InputMediaAudio>),
    InputMediaDocument(Box<InputMediaDocument>),
    InputMediaPhoto(Box<InputMediaPhoto>),
    InputMediaVideo(Box<InputMediaVideo>),
    InputMediaVoiceNote(Box<InputMediaVoiceNote>),
}

impl<'de> serde::Deserialize<'de> for InputMediaAnimationUnion {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("animation") => 0usize,
            Some("audio") => 1usize,
            Some("document") => 2usize,
            Some("photo") => 3usize,
            Some("video") => 4usize,
            Some("voice_note") => 5usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `InputMediaAnimationUnion` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `InputMediaAnimationUnion`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value::<InputMediaAnimation>(value)
                .map(|inner| InputMediaAnimationUnion::InputMediaAnimation(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value::<InputMediaAudio>(value)
                .map(|inner| InputMediaAnimationUnion::InputMediaAudio(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value::<InputMediaDocument>(value)
                .map(|inner| InputMediaAnimationUnion::InputMediaDocument(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            3 => serde_json::from_value::<InputMediaPhoto>(value)
                .map(|inner| InputMediaAnimationUnion::InputMediaPhoto(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            4 => serde_json::from_value::<InputMediaVideo>(value)
                .map(|inner| InputMediaAnimationUnion::InputMediaVideo(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            5 => serde_json::from_value::<InputMediaVoiceNote>(value)
                .map(|inner| InputMediaAnimationUnion::InputMediaVoiceNote(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// Union of `InlineKeyboardMarkup`, `ReplyKeyboardMarkup`, `ReplyKeyboardRemove`, `ForceReply` as documented under its own documentation page.
///
/// Decoding relies on JSON-shape disjointness between members
/// (`#[serde(untagged)]`); more-specific required-field supersets precede subsets.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ReplyMarkup {
    InlineKeyboardMarkup(InlineKeyboardMarkup),
    ReplyKeyboardMarkup(ReplyKeyboardMarkup),
    ReplyKeyboardRemove(ReplyKeyboardRemove),
    ForceReply(ForceReply),
}

/// Union of `InputMediaAudio`, `InputMediaDocument`, `InputMediaLivePhoto`, `InputMediaPhoto`, `InputMediaVideo` as documented by a composite field or return expression.
///
/// Dispatches deserialization by the `type` discriminator field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum InputMediaAudioUnion {
    InputMediaAudio(Box<InputMediaAudio>),
    InputMediaDocument(Box<InputMediaDocument>),
    InputMediaLivePhoto(Box<InputMediaLivePhoto>),
    InputMediaPhoto(Box<InputMediaPhoto>),
    InputMediaVideo(Box<InputMediaVideo>),
}

impl<'de> serde::Deserialize<'de> for InputMediaAudioUnion {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let target = match value.get("type").and_then(serde_json::Value::as_str) {
            Some("audio") => 0usize,
            Some("document") => 1usize,
            Some("live_photo") => 2usize,
            Some("photo") => 3usize,
            Some("video") => 4usize,
            Some(other) => {
                return Err(serde::de::Error::custom(format!(
                    "unknown `InputMediaAudioUnion` variant tag `{other}` in field `type`"
                )));
            }
            None => {
                return Err(serde::de::Error::custom(
                    "missing or non-string discriminator field `type` for `InputMediaAudioUnion`",
                ));
            }
        };
        match target {
            0 => serde_json::from_value::<InputMediaAudio>(value)
                .map(|inner| InputMediaAudioUnion::InputMediaAudio(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            1 => serde_json::from_value::<InputMediaDocument>(value)
                .map(|inner| InputMediaAudioUnion::InputMediaDocument(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            2 => serde_json::from_value::<InputMediaLivePhoto>(value)
                .map(|inner| InputMediaAudioUnion::InputMediaLivePhoto(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            3 => serde_json::from_value::<InputMediaPhoto>(value)
                .map(|inner| InputMediaAudioUnion::InputMediaPhoto(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            4 => serde_json::from_value::<InputMediaVideo>(value)
                .map(|inner| InputMediaAudioUnion::InputMediaVideo(Box::new(inner)))
                .map_err(serde::de::Error::custom),
            _ => unreachable!(),
        }
    }
}

/// `AcceptedGiftTypes` — see the [official definition](https://core.telegram.org/bots/api#acceptedgifttypes).
/// This object describes the types of gifts that can be gifted to a user or a chat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AcceptedGiftTypes {
    /// True , if unlimited regular gifts are accepted
    pub unlimited_gifts: bool,
    /// True , if limited regular gifts are accepted
    pub limited_gifts: bool,
    /// True , if unique gifts or gifts that can be upgraded to unique for free are accepted
    pub unique_gifts: bool,
    /// True , if a Telegram Premium subscription is accepted
    pub premium_subscription: bool,
    /// True , if transfers of unique gifts from channels are accepted
    pub gifts_from_channels: bool,
}

/// `AffiliateInfo` — see the [official definition](https://core.telegram.org/bots/api#affiliateinfo).
/// Contains information about the affiliate that received a commission via this transaction.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AffiliateInfo {
    /// Optional . The bot or the user that received an affiliate commission if it was received by a bot
    /// or a user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affiliate_user: Option<User>,
    /// Optional . The chat that received an affiliate commission if it was received by a chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affiliate_chat: Option<Chat>,
    /// The number of Telegram Stars received by the affiliate for each 1000 Telegram Stars received by
    /// the bot from referred users
    pub commission_per_mille: i64,
    /// Integer amount of Telegram Stars received by the affiliate from the transaction, rounded to 0; can
    /// be negative for refunds
    pub amount: i64,
    /// Optional . The number of 1/1000000000 shares of Telegram Stars received by the affiliate; from
    /// -999999999 to 999999999; can be negative for refunds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nanostar_amount: Option<i64>,
}

/// `Animation` — see the [official definition](https://core.telegram.org/bots/api#animation).
/// This object represents an animation file (GIF or H.264/MPEG-4 AVC video without sound).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Animation {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different
    /// bots. Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Video width as defined by the sender
    pub width: i64,
    /// Video height as defined by the sender
    pub height: i64,
    /// Duration of the video in seconds as defined by the sender
    pub duration: i64,
    /// Optional . Animation thumbnail as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<PhotoSize>,
    /// Optional . Original animation filename as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// Optional . MIME type of the file as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// Optional . File size in bytes. It can be bigger than 2^31 and some programming languages may have
    /// difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed
    /// 64-bit integer or double-precision float type are safe for storing this value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}

/// `Audio` — see the [official definition](https://core.telegram.org/bots/api#audio).
/// This object represents an audio file to be treated as music by the Telegram clients.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Audio {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different
    /// bots. Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Duration of the audio in seconds as defined by the sender
    pub duration: i64,
    /// Optional . Performer of the audio as defined by the sender or by audio tags
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performer: Option<String>,
    /// Optional . Title of the audio as defined by the sender or by audio tags
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional . Original filename as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// Optional . MIME type of the file as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// Optional . File size in bytes. It can be bigger than 2^31 and some programming languages may have
    /// difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed
    /// 64-bit integer or double-precision float type are safe for storing this value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
    /// Optional . Thumbnail of the album cover to which the music file belongs
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<PhotoSize>,
}

/// `BackgroundFillFreeformGradient` — see the [official definition](https://core.telegram.org/bots/api#backgroundfillfreeformgradient).
/// The background is a freeform gradient that rotates after every message in the chat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BackgroundFillFreeformGradient {
    /// Type of the background fill, always “freeform_gradient”
    pub r#type: String,
    /// A list of the 3 or 4 base colors that are used to generate the freeform gradient in the RGB24
    /// format
    pub colors: Vec<i64>,
}

impl Default for BackgroundFillFreeformGradient {
    fn default() -> Self {
        Self {
            r#type: "freeform_gradient".to_owned(),
            colors: Default::default(),
        }
    }
}

/// `BackgroundFillGradient` — see the [official definition](https://core.telegram.org/bots/api#backgroundfillgradient).
/// The background is a gradient fill.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BackgroundFillGradient {
    /// Type of the background fill, always “gradient”
    pub r#type: String,
    /// Top color of the gradient in the RGB24 format
    pub top_color: i64,
    /// Bottom color of the gradient in the RGB24 format
    pub bottom_color: i64,
    /// Clockwise rotation angle of the background fill in degrees; 0-359
    pub rotation_angle: i64,
}

impl Default for BackgroundFillGradient {
    fn default() -> Self {
        Self {
            r#type: "gradient".to_owned(),
            top_color: Default::default(),
            bottom_color: Default::default(),
            rotation_angle: Default::default(),
        }
    }
}

/// `BackgroundFillSolid` — see the [official definition](https://core.telegram.org/bots/api#backgroundfillsolid).
/// The background is filled using the selected color.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BackgroundFillSolid {
    /// Type of the background fill, always “solid”
    pub r#type: String,
    /// The color of the background fill in the RGB24 format
    pub color: i64,
}

impl Default for BackgroundFillSolid {
    fn default() -> Self {
        Self {
            r#type: "solid".to_owned(),
            color: Default::default(),
        }
    }
}

/// `BackgroundTypeChatTheme` — see the [official definition](https://core.telegram.org/bots/api#backgroundtypechattheme).
/// The background is taken directly from a built-in chat theme.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BackgroundTypeChatTheme {
    /// Type of the background, always “chat_theme”
    pub r#type: String,
    /// Name of the chat theme, which is usually an emoji
    pub theme_name: String,
}

impl Default for BackgroundTypeChatTheme {
    fn default() -> Self {
        Self {
            r#type: "chat_theme".to_owned(),
            theme_name: Default::default(),
        }
    }
}

/// `BackgroundTypeFill` — see the [official definition](https://core.telegram.org/bots/api#backgroundtypefill).
/// The background is automatically filled based on the selected colors.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BackgroundTypeFill {
    /// Type of the background, always “fill”
    pub r#type: String,
    /// The background fill
    pub fill: BackgroundFill,
    /// Dimming of the background in dark themes, as a percentage; 0-100
    pub dark_theme_dimming: i64,
}

/// `BackgroundTypePattern` — see the [official definition](https://core.telegram.org/bots/api#backgroundtypepattern).
/// The background is a .PNG or .TGV (gzipped subset of SVG with MIME type
/// “application/x-tgwallpattern”) pattern to be combined with the background fill chosen by the user.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BackgroundTypePattern {
    /// Type of the background, always “pattern”
    pub r#type: String,
    /// Document with the pattern
    pub document: Document,
    /// The background fill that is combined with the pattern
    pub fill: BackgroundFill,
    /// Intensity of the pattern when it is shown above the filled background; 0-100
    pub intensity: i64,
    /// Optional . True , if the background fill must be applied only to the pattern itself. All other
    /// pixels are black in this case. For dark themes only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_inverted: Option<bool>,
    /// Optional . True , if the background moves slightly when the device is tilted
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_moving: Option<bool>,
}

/// `BackgroundTypeWallpaper` — see the [official definition](https://core.telegram.org/bots/api#backgroundtypewallpaper).
/// The background is a wallpaper in the JPEG format.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BackgroundTypeWallpaper {
    /// Type of the background, always “wallpaper”
    pub r#type: String,
    /// Document with the wallpaper
    pub document: Document,
    /// Dimming of the background in dark themes, as a percentage; 0-100
    pub dark_theme_dimming: i64,
    /// Optional . True , if the wallpaper is downscaled to fit in a 450x450 square and then box-blurred
    /// with radius 12
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_blurred: Option<bool>,
    /// Optional . True , if the background moves slightly when the device is tilted
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_moving: Option<bool>,
}

impl Default for BackgroundTypeWallpaper {
    fn default() -> Self {
        Self {
            r#type: "wallpaper".to_owned(),
            document: Default::default(),
            dark_theme_dimming: Default::default(),
            is_blurred: None,
            is_moving: None,
        }
    }
}

/// `Birthdate` — see the [official definition](https://core.telegram.org/bots/api#birthdate).
/// Describes the birthdate of a user.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Birthdate {
    /// Day of the user's birth; 1-31
    pub day: i64,
    /// Month of the user's birth; 1-12
    pub month: i64,
    /// Optional . Year of the user's birth
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<i64>,
}

/// `BotAccessSettings` — see the [official definition](https://core.telegram.org/bots/api#botaccesssettings).
/// This object describes the access settings of a bot.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BotAccessSettings {
    /// True , if only selected users can access the bot. The bot's owner can always access it.
    pub is_access_restricted: bool,
    /// Optional . The list of other users who have access to the bot if the access is restricted
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_users: Option<Vec<User>>,
}

/// `BotCommand` — see the [official definition](https://core.telegram.org/bots/api#botcommand).
/// This object represents a bot command.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BotCommand {
    /// Text of the command; 1-32 characters. Can contain only lowercase English letters, digits and
    /// underscores.
    pub command: String,
    /// Description of the command; 1-256 characters
    pub description: String,
    /// Optional . True , if the command sends an ephemeral message, which can be seen only by the sender
    /// of the message and the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_ephemeral: Option<bool>,
}

/// `BotCommandScopeAllChatAdministrators` — see the [official definition](https://core.telegram.org/bots/api#botcommandscopeallchatadministrators).
/// Represents the scope of bot commands, covering all group and supergroup chat administrators.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BotCommandScopeAllChatAdministrators {
    /// Scope type, must be all_chat_administrators
    pub r#type: String,
}

impl Default for BotCommandScopeAllChatAdministrators {
    fn default() -> Self {
        Self {
            r#type: "all_chat_administrators".to_owned(),
        }
    }
}

/// `BotCommandScopeAllGroupChats` — see the [official definition](https://core.telegram.org/bots/api#botcommandscopeallgroupchats).
/// Represents the scope of bot commands, covering all group and supergroup chats.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BotCommandScopeAllGroupChats {
    /// Scope type, must be all_group_chats
    pub r#type: String,
}

impl Default for BotCommandScopeAllGroupChats {
    fn default() -> Self {
        Self {
            r#type: "all_group_chats".to_owned(),
        }
    }
}

/// `BotCommandScopeAllPrivateChats` — see the [official definition](https://core.telegram.org/bots/api#botcommandscopeallprivatechats).
/// Represents the scope of bot commands, covering all private chats.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BotCommandScopeAllPrivateChats {
    /// Scope type, must be all_private_chats
    pub r#type: String,
}

impl Default for BotCommandScopeAllPrivateChats {
    fn default() -> Self {
        Self {
            r#type: "all_private_chats".to_owned(),
        }
    }
}

/// `BotCommandScopeChat` — see the [official definition](https://core.telegram.org/bots/api#botcommandscopechat).
/// Represents the scope of bot commands, covering a specific chat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BotCommandScopeChat {
    /// Scope type, must be chat
    pub r#type: String,
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    /// . Channel direct messages chats and channel chats aren't supported.
    pub chat_id: crate::chat_id::ChatId,
}

/// `BotCommandScopeChatAdministrators` — see the [official definition](https://core.telegram.org/bots/api#botcommandscopechatadministrators).
/// Represents the scope of bot commands, covering all administrators of a specific group or
/// supergroup chat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BotCommandScopeChatAdministrators {
    /// Scope type, must be chat_administrators
    pub r#type: String,
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    /// . Channel direct messages chats and channel chats aren't supported.
    pub chat_id: crate::chat_id::ChatId,
}

/// `BotCommandScopeChatMember` — see the [official definition](https://core.telegram.org/bots/api#botcommandscopechatmember).
/// Represents the scope of bot commands, covering a specific member of a group or supergroup chat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BotCommandScopeChatMember {
    /// Scope type, must be chat_member
    pub r#type: String,
    /// Unique identifier for the target chat or username of the target supergroup in the format @username
    /// . Channel direct messages chats and channel chats aren't supported.
    pub chat_id: crate::chat_id::ChatId,
    /// Unique identifier of the target user
    pub user_id: i64,
}

/// `BotCommandScopeDefault` — see the [official definition](https://core.telegram.org/bots/api#botcommandscopedefault).
/// Represents the default scope of bot commands. Default commands are used if no commands with a
/// narrower scope are specified for the user.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BotCommandScopeDefault {
    /// Scope type, must be default
    pub r#type: String,
}

impl Default for BotCommandScopeDefault {
    fn default() -> Self {
        Self {
            r#type: "default".to_owned(),
        }
    }
}

/// `BotDescription` — see the [official definition](https://core.telegram.org/bots/api#botdescription).
/// This object represents the bot's description.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BotDescription {
    /// The bot's description
    pub description: String,
}

/// `BotName` — see the [official definition](https://core.telegram.org/bots/api#botname).
/// This object represents the bot's name.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BotName {
    /// The bot's name
    pub name: String,
}

/// `BotShortDescription` — see the [official definition](https://core.telegram.org/bots/api#botshortdescription).
/// This object represents the bot's short description.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BotShortDescription {
    /// The bot's short description
    pub short_description: String,
}

/// `BotSubscriptionUpdated` — see the [official definition](https://core.telegram.org/bots/api#botsubscriptionupdated).
/// This object contains information about changes to a user payment subscription toward the current
/// bot.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BotSubscriptionUpdated {
    /// User who subscribed for payments toward the bot
    pub user: User,
    /// Bot-specified invoice payload
    pub invoice_payload: String,
    /// The new state of the subscription. Currently, it can be one of “canceled” if the user canceled the
    /// subscription, “active” if the user re-enabled a previously canceled subscription, or “failed” if
    /// payment for the subscription failed.
    pub state: String,
}

/// `BusinessBotRights` — see the [official definition](https://core.telegram.org/bots/api#businessbotrights).
/// Represents the rights of a business bot.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BusinessBotRights {
    /// Optional . True , if the bot can send and edit messages in the private chats that had incoming
    /// messages in the last 24 hours
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_reply: Option<bool>,
    /// Optional . True , if the bot can mark incoming private messages as read
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_read_messages: Option<bool>,
    /// Optional . True , if the bot can delete messages sent by the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_delete_sent_messages: Option<bool>,
    /// Optional . True , if the bot can delete all private messages in managed chats
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_delete_all_messages: Option<bool>,
    /// Optional . True , if the bot can edit the first and last name of the business account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_edit_name: Option<bool>,
    /// Optional . True , if the bot can edit the bio of the business account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_edit_bio: Option<bool>,
    /// Optional . True , if the bot can edit the profile photo of the business account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_edit_profile_photo: Option<bool>,
    /// Optional . True , if the bot can edit the username of the business account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_edit_username: Option<bool>,
    /// Optional . True , if the bot can change the privacy settings pertaining to gifts for the business
    /// account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_change_gift_settings: Option<bool>,
    /// Optional . True , if the bot can view gifts and the amount of Telegram Stars owned by the business
    /// account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_view_gifts_and_stars: Option<bool>,
    /// Optional . True , if the bot can convert regular gifts owned by the business account to Telegram
    /// Stars
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_convert_gifts_to_stars: Option<bool>,
    /// Optional . True , if the bot can transfer and upgrade gifts owned by the business account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_transfer_and_upgrade_gifts: Option<bool>,
    /// Optional . True , if the bot can transfer Telegram Stars received by the business account to its
    /// own account, or use them to upgrade and transfer gifts
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_transfer_stars: Option<bool>,
    /// Optional . True , if the bot can post, edit and delete stories on behalf of the business account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_stories: Option<bool>,
}

/// `BusinessConnection` — see the [official definition](https://core.telegram.org/bots/api#businessconnection).
/// Describes the connection of the bot with a business account.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BusinessConnection {
    /// Unique identifier of the business connection
    pub id: String,
    /// Business account user that created the business connection
    pub user: User,
    /// Identifier of a private chat with the user who created the business connection. This number may
    /// have more than 32 significant bits and some programming languages may have difficulty/silent
    /// defects in interpreting it. But it has at most 52 significant bits, so a 64-bit integer or
    /// double-precision float type are safe for storing this identifier.
    pub user_chat_id: i64,
    /// Date the connection was established in Unix time
    pub date: i64,
    /// Optional . Rights of the business bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rights: Option<BusinessBotRights>,
    /// True , if the connection is active
    pub is_enabled: bool,
}

/// `BusinessIntro` — see the [official definition](https://core.telegram.org/bots/api#businessintro).
/// Contains information about the start page settings of a Telegram Business account.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BusinessIntro {
    /// Optional . Title text of the business intro
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional . Message text of the business intro
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Optional . Sticker of the business intro
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sticker: Option<Sticker>,
}

/// `BusinessLocation` — see the [official definition](https://core.telegram.org/bots/api#businesslocation).
/// Contains information about the location of a Telegram Business account.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BusinessLocation {
    /// Address of the business
    pub address: String,
    /// Optional . Location of the business
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
}

/// `BusinessMessagesDeleted` — see the [official definition](https://core.telegram.org/bots/api#businessmessagesdeleted).
/// This object is received when messages are deleted from a connected business account.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BusinessMessagesDeleted {
    /// Unique identifier of the business connection
    pub business_connection_id: String,
    /// Information about a chat in the business account. The bot may not have access to the chat or the
    /// corresponding user.
    pub chat: Chat,
    /// The list of identifiers of deleted messages in the chat of the business account
    pub message_ids: Vec<i64>,
}

/// `BusinessOpeningHours` — see the [official definition](https://core.telegram.org/bots/api#businessopeninghours).
/// Describes the opening hours of a business.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BusinessOpeningHours {
    /// Unique name of the time zone for which the opening hours are defined
    pub time_zone_name: String,
    /// List of time intervals describing business opening hours
    pub opening_hours: Vec<BusinessOpeningHoursInterval>,
}

/// `BusinessOpeningHoursInterval` — see the [official definition](https://core.telegram.org/bots/api#businessopeninghoursinterval).
/// Describes an interval of time during which a business is open.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BusinessOpeningHoursInterval {
    /// The minute's sequence number in a week, starting on Monday, marking the start of the time interval
    /// during which the business is open; 0 - 7 * 24 * 60
    pub opening_minute: i64,
    /// The minute's sequence number in a week, starting on Monday, marking the end of the time interval
    /// during which the business is open; 0 - 8 * 24 * 60
    pub closing_minute: i64,
}

/// `CallbackGame` — see the [official definition](https://core.telegram.org/bots/api#callbackgame).
/// A placeholder, currently holds no information. Use BotFather to set up your game.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CallbackGame {}

/// `CallbackQuery` — see the [official definition](https://core.telegram.org/bots/api#callbackquery).
/// This object represents an incoming callback query from a callback button in an inline keyboard .
/// If the button that originated the query was attached to a message sent by the bot, the field
/// message will be present. If the button was attached to a message sent via the bot (in inline mode
/// ), the field inline_message_id will be present. Exactly one of the fields data or game_short_name
/// will be present.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CallbackQuery {
    /// Unique identifier for this query
    pub id: String,
    /// Sender
    pub from: User,
    /// Optional . Message sent by the bot with the callback button that originated the query
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<MaybeInaccessibleMessage>,
    /// Optional . Identifier of the message sent via the bot in inline mode, that originated the query
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
    /// Global identifier, uniquely corresponding to the chat to which the message with the callback
    /// button was sent. Useful for high scores in games .
    pub chat_instance: String,
    /// Optional . Data associated with the callback button. Be aware that the message originated the
    /// query can contain no callback buttons with this data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    /// Optional . Short name of a Game to be returned, serves as the unique identifier for the game
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_short_name: Option<String>,
}

/// `Chat` — see the [official definition](https://core.telegram.org/bots/api#chat).
/// This object represents a chat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Chat {
    /// Unique identifier for this chat. This number may have more than 32 significant bits and some
    /// programming languages may have difficulty/silent defects in interpreting it. But it has at most 52
    /// significant bits, so a signed 64-bit integer or double-precision float type are safe for storing
    /// this identifier.
    pub id: i64,
    /// Type of the chat, can be either “private”, “group”, “supergroup” or “channel”
    pub r#type: String,
    /// Optional . Title, for supergroups, channels and group chats
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional . Username, for private chats, supergroups and channels if available
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Optional . First name of the other party in a private chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Optional . Last name of the other party in a private chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Optional . True , if the supergroup chat is a forum (has topics enabled)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_forum: Option<bool>,
    /// Optional . True , if the chat is the direct messages chat of a channel
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_direct_messages: Option<bool>,
}

/// `ChatAdministratorRights` — see the [official definition](https://core.telegram.org/bots/api#chatadministratorrights).
/// Represents the rights of an administrator in a chat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatAdministratorRights {
    /// True , if the user's presence in the chat is hidden
    pub is_anonymous: bool,
    /// True , if the administrator can access the chat event log, get boost list, see hidden supergroup
    /// and channel members, report spam messages, ignore slow mode, and send messages to the chat without
    /// paying Telegram Stars. Implied by any other administrator privilege.
    pub can_manage_chat: bool,
    /// True , if the administrator can delete messages of other users
    pub can_delete_messages: bool,
    /// True , if the administrator can manage video chats
    pub can_manage_video_chats: bool,
    /// True , if the administrator can restrict, ban or unban chat members, or access supergroup
    /// statistics
    pub can_restrict_members: bool,
    /// True , if the administrator can add new administrators with a subset of their own privileges or
    /// demote administrators that they have promoted, directly or indirectly (promoted by administrators
    /// that were appointed by the user)
    pub can_promote_members: bool,
    /// True , if the user is allowed to change the chat title, photo and other settings
    pub can_change_info: bool,
    /// True , if the user is allowed to invite new users to the chat
    pub can_invite_users: bool,
    /// True , if the administrator can post stories to the chat
    pub can_post_stories: bool,
    /// True , if the administrator can edit stories posted by other users, post stories to the chat page,
    /// pin chat stories, and access the chat's story archive
    pub can_edit_stories: bool,
    /// True , if the administrator can delete stories posted by other users
    pub can_delete_stories: bool,
    /// Optional . True , if the administrator can post messages in the channel, approve suggested posts,
    /// or access channel statistics; for channels only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_post_messages: Option<bool>,
    /// Optional . True , if the administrator can edit messages of other users and can pin messages; for
    /// channels only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_edit_messages: Option<bool>,
    /// Optional . True , if the user is allowed to pin messages; for groups and supergroups only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_pin_messages: Option<bool>,
    /// Optional . True , if the user is allowed to create, rename, close, and reopen forum topics; for
    /// supergroups only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_topics: Option<bool>,
    /// Optional . True , if the administrator can manage direct messages of the channel and decline
    /// suggested posts; for channels only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_direct_messages: Option<bool>,
    /// Optional . True , if the administrator can edit the tags of regular members; for groups and
    /// supergroups only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_tags: Option<bool>,
    /// True , if the administrator can manage chat welcome messages or directly send them in the case of
    /// bots
    pub can_send_welcome_messages: bool,
}

/// `ChatBackground` — see the [official definition](https://core.telegram.org/bots/api#chatbackground).
/// This object represents a chat background.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatBackground {
    /// Type of the background
    pub r#type: BackgroundType,
}

/// `ChatBoost` — see the [official definition](https://core.telegram.org/bots/api#chatboost).
/// This object contains information about a chat boost.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatBoost {
    /// Unique identifier of the boost
    pub boost_id: String,
    /// Point in time (Unix timestamp) when the chat was boosted
    pub add_date: i64,
    /// Point in time (Unix timestamp) when the boost will automatically expire, unless the booster's
    /// Telegram Premium subscription is prolonged
    pub expiration_date: i64,
    /// Source of the added boost
    pub source: ChatBoostSource,
}

/// `ChatBoostAdded` — see the [official definition](https://core.telegram.org/bots/api#chatboostadded).
/// This object represents a service message about a user boosting a chat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatBoostAdded {
    /// Number of boosts added by the user
    pub boost_count: i64,
}

/// `ChatBoostRemoved` — see the [official definition](https://core.telegram.org/bots/api#chatboostremoved).
/// This object represents a boost removed from a chat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatBoostRemoved {
    /// Chat which was boosted
    pub chat: Chat,
    /// Unique identifier of the boost
    pub boost_id: String,
    /// Point in time (Unix timestamp) when the boost was removed
    pub remove_date: i64,
    /// Source of the removed boost
    pub source: ChatBoostSource,
}

/// `ChatBoostSourceGiftCode` — see the [official definition](https://core.telegram.org/bots/api#chatboostsourcegiftcode).
/// The boost was obtained by the creation of Telegram Premium gift codes to boost a chat. Each such
/// code boosts the chat 4 times for the duration of the corresponding Telegram Premium subscription.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatBoostSourceGiftCode {
    /// Source of the boost, always “gift_code”
    pub source: String,
    /// User for which the gift code was created
    pub user: User,
}

impl Default for ChatBoostSourceGiftCode {
    fn default() -> Self {
        Self {
            source: "gift_code".to_owned(),
            user: Default::default(),
        }
    }
}

/// `ChatBoostSourceGiveaway` — see the [official definition](https://core.telegram.org/bots/api#chatboostsourcegiveaway).
/// The boost was obtained by the creation of a Telegram Premium or a Telegram Star giveaway. This
/// boosts the chat 4 times for the duration of the corresponding Telegram Premium subscription for
/// Telegram Premium giveaways and prize_star_count / 500 times for one year for Telegram Star
/// giveaways.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatBoostSourceGiveaway {
    /// Source of the boost, always “giveaway”
    pub source: String,
    /// Identifier of a message in the chat with the giveaway; the message could have been deleted
    /// already. May be 0 if the message isn't sent yet.
    pub giveaway_message_id: i64,
    /// Optional . User that won the prize in the giveaway if any; for Telegram Premium giveaways only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// Optional . The number of Telegram Stars to be split between giveaway winners; for Telegram Star
    /// giveaways only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prize_star_count: Option<i64>,
    /// Optional . True , if the giveaway was completed, but there was no user to win the prize
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_unclaimed: Option<bool>,
}

impl Default for ChatBoostSourceGiveaway {
    fn default() -> Self {
        Self {
            source: "giveaway".to_owned(),
            giveaway_message_id: Default::default(),
            user: None,
            prize_star_count: None,
            is_unclaimed: None,
        }
    }
}

/// `ChatBoostSourcePremium` — see the [official definition](https://core.telegram.org/bots/api#chatboostsourcepremium).
/// The boost was obtained by subscribing to Telegram Premium or by gifting a Telegram Premium
/// subscription to another user.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatBoostSourcePremium {
    /// Source of the boost, always “premium”
    pub source: String,
    /// User that boosted the chat
    pub user: User,
}

impl Default for ChatBoostSourcePremium {
    fn default() -> Self {
        Self {
            source: "premium".to_owned(),
            user: Default::default(),
        }
    }
}

/// `ChatBoostUpdated` — see the [official definition](https://core.telegram.org/bots/api#chatboostupdated).
/// This object represents a boost added to a chat or changed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatBoostUpdated {
    /// Chat which was boosted
    pub chat: Chat,
    /// Information about the chat boost
    pub boost: ChatBoost,
}

/// `ChatFullInfo` — see the [official definition](https://core.telegram.org/bots/api#chatfullinfo).
/// This object contains full information about a chat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatFullInfo {
    /// Unique identifier for this chat. This number may have more than 32 significant bits and some
    /// programming languages may have difficulty/silent defects in interpreting it. But it has at most 52
    /// significant bits, so a signed 64-bit integer or double-precision float type are safe for storing
    /// this identifier.
    pub id: i64,
    /// Type of the chat, can be either “private”, “group”, “supergroup” or “channel”
    pub r#type: String,
    /// Optional . Title, for supergroups, channels and group chats
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional . Username, for private chats, supergroups and channels if available
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Optional . First name of the other party in a private chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Optional . Last name of the other party in a private chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Optional . True , if the supergroup chat is a forum (has topics enabled)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_forum: Option<bool>,
    /// Optional . True , if the chat is the direct messages chat of a channel
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_direct_messages: Option<bool>,
    /// Identifier of the accent color for the chat name and backgrounds of the chat photo, reply header,
    /// and link preview. See accent colors for more details.
    pub accent_color_id: i64,
    /// The maximum number of reactions that can be set on a message in the chat
    pub max_reaction_count: i64,
    /// Optional . Chat photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<ChatPhoto>,
    /// Optional . If non-empty, the list of all active chat usernames ; for private chats, supergroups
    /// and channels
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_usernames: Option<Vec<String>>,
    /// Optional . For private chats, the date of birth of the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub birthdate: Option<Birthdate>,
    /// Optional . For private chats with business accounts, the intro of the business
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_intro: Option<BusinessIntro>,
    /// Optional . For private chats with business accounts, the location of the business
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_location: Option<BusinessLocation>,
    /// Optional . For private chats with business accounts, the opening hours of the business
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_opening_hours: Option<BusinessOpeningHours>,
    /// Optional . For private chats, the personal channel of the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub personal_chat: Option<Chat>,
    /// Optional . Information about the corresponding channel chat; for direct messages chats only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_chat: Option<Chat>,
    /// Optional . List of available reactions allowed in the chat. If omitted, then all emoji reactions
    /// are allowed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available_reactions: Option<Vec<ReactionType>>,
    /// Optional . Custom emoji identifier of the emoji chosen by the chat for the reply header and link
    /// preview background
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_custom_emoji_id: Option<String>,
    /// Optional . Identifier of the accent color for the chat's profile background. See profile accent
    /// colors for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_accent_color_id: Option<i64>,
    /// Optional . Custom emoji identifier of the emoji chosen by the chat for its profile background
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_background_custom_emoji_id: Option<String>,
    /// Optional . Custom emoji identifier of the emoji status of the chat or the other party in a private
    /// chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emoji_status_custom_emoji_id: Option<String>,
    /// Optional . Expiration date of the emoji status of the chat or the other party in a private chat,
    /// in Unix time, if any
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emoji_status_expiration_date: Option<i64>,
    /// Optional . Bio of the other party in a private chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bio: Option<String>,
    /// Optional . True , if privacy settings of the other party in the private chat allows to use
    /// tg://user?id=<user_id> links only in chats with the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_private_forwards: Option<bool>,
    /// Optional . True , if the privacy settings of the other party restrict sending voice and video note
    /// messages in the private chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_restricted_voice_and_video_messages: Option<bool>,
    /// Optional . True , if users need to join the supergroup before they can send messages
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub join_to_send_messages: Option<bool>,
    /// Optional . True , if all users directly joining the supergroup without using an invite link need
    /// to be approved by supergroup administrators
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub join_by_request: Option<bool>,
    /// Optional . Description, for groups, supergroups and channel chats
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional . Primary invite link, for groups, supergroups and channel chats
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invite_link: Option<String>,
    /// Optional . The most recent pinned message (by sending date)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned_message: Option<Message>,
    /// Optional . Default chat member permissions, for groups and supergroups
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<ChatPermissions>,
    /// Information about types of gifts that are accepted by the chat or by the corresponding user for
    /// private chats
    pub accepted_gift_types: AcceptedGiftTypes,
    /// Optional . True , if paid media messages can be sent or forwarded to the channel chat. The field
    /// is available only for channel chats.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_paid_media: Option<bool>,
    /// Optional . For supergroups, the minimum allowed delay between consecutive messages sent by each
    /// unprivileged user; in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slow_mode_delay: Option<i64>,
    /// Optional . For supergroups, the minimum number of boosts that a non-administrator user needs to
    /// add in order to ignore slow mode and chat permissions
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unrestrict_boost_count: Option<i64>,
    /// Optional . The time after which all messages sent to the chat will be automatically deleted; in
    /// seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_auto_delete_time: Option<i64>,
    /// Optional . True , if aggressive anti-spam checks are enabled in the supergroup. The field is only
    /// available to chat administrators.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_aggressive_anti_spam_enabled: Option<bool>,
    /// Optional . True , if non-administrators can only get the list of bots and administrators in the
    /// chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_hidden_members: Option<bool>,
    /// Optional . True , if messages from the chat can't be forwarded to other chats
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_protected_content: Option<bool>,
    /// Optional . True , if new chat members will have access to old messages; available only to chat
    /// administrators
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_visible_history: Option<bool>,
    /// Optional . For supergroups, name of the group sticker set
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sticker_set_name: Option<String>,
    /// Optional . True , if the bot can change the group sticker set
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_set_sticker_set: Option<bool>,
    /// Optional . For supergroups, the name of the group's custom emoji sticker set. Custom emoji from
    /// this set can be used by all users and bots in the group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_emoji_sticker_set_name: Option<String>,
    /// Optional . Unique identifier for the linked chat, i.e. the discussion group identifier for a
    /// channel and vice versa; for supergroups and channel chats. This identifier may be greater than 32
    /// bits and some programming languages may have difficulty/silent defects in interpreting it. But it
    /// is smaller than 52 bits, so a signed 64 bit integer or double-precision float type are safe for
    /// storing this identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub linked_chat_id: Option<i64>,
    /// Optional . For supergroups, the location to which the supergroup is connected
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<ChatLocation>,
    /// Optional . For private chats, the rating of the user if any
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<UserRating>,
    /// Optional . For private chats, the first audio added to the profile of the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_profile_audio: Option<Audio>,
    /// Optional . The color scheme based on a unique gift that must be used for the chat's name, message
    /// replies and link previews
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_gift_colors: Option<UniqueGiftColors>,
    /// Optional . The number of Telegram Stars a general user has to pay to send a message to the chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_message_star_count: Option<i64>,
    /// Optional . The bot that processes join request queries in the chat. The field is only available to
    /// chat administrators.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guard_bot: Option<User>,
    /// Optional . The Community to which the chat belongs
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community: Option<Community>,
}

/// `ChatInviteLink` — see the [official definition](https://core.telegram.org/bots/api#chatinvitelink).
/// Represents an invite link for a chat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatInviteLink {
    /// The invite link. If the link was created by another chat administrator, then the second part of
    /// the link will be replaced with “…”.
    pub invite_link: String,
    /// Creator of the link
    pub creator: User,
    /// True , if users joining the chat via the link need to be approved by chat administrators
    pub creates_join_request: bool,
    /// True , if the link is primary
    pub is_primary: bool,
    /// True , if the link is revoked
    pub is_revoked: bool,
    /// Optional . Invite link name
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Optional . Point in time (Unix timestamp) when the link will expire or has been expired
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expire_date: Option<i64>,
    /// Optional . The maximum number of users that can be members of the chat simultaneously after
    /// joining the chat via this invite link; 1-99999
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member_limit: Option<i64>,
    /// Optional . Number of pending join requests created using this link
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_join_request_count: Option<i64>,
    /// Optional . The number of seconds the subscription will be active for before the next payment
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription_period: Option<i64>,
    /// Optional . The amount of Telegram Stars a user must pay initially and after each subsequent
    /// subscription period to be a member of the chat using the link
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription_price: Option<i64>,
}

/// `ChatJoinRequest` — see the [official definition](https://core.telegram.org/bots/api#chatjoinrequest).
/// Represents a join request sent to a chat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatJoinRequest {
    /// Chat to which the request was sent
    pub chat: Chat,
    /// User that sent the join request
    pub from: User,
    /// Identifier of a private chat with the user who sent the join request. This number may have more
    /// than 32 significant bits and some programming languages may have difficulty/silent defects in
    /// interpreting it. But it has at most 52 significant bits, so a 64-bit integer or double-precision
    /// float type are safe for storing this identifier. The bot can use this identifier for 5 minutes to
    /// send messages until the join request is processed, assuming no other administrator contacted the
    /// user.
    pub user_chat_id: i64,
    /// Date the request was sent in Unix time
    pub date: i64,
    /// Optional . Bio of the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bio: Option<String>,
    /// Optional . Chat invite link that was used by the user to send the join request
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invite_link: Option<ChatInviteLink>,
    /// Optional . Identifier of the join request query; for bots assigned to process join requests only.
    /// If present, then the bot must call sendChatJoinRequestWebApp or directly call
    /// answerChatJoinRequestQuery within 10 seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query_id: Option<String>,
}

/// `ChatLocation` — see the [official definition](https://core.telegram.org/bots/api#chatlocation).
/// Represents a location to which a chat is connected.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatLocation {
    /// The location to which the supergroup is connected. Can't be a live location.
    pub location: Location,
    /// Location address; 1-64 characters, as defined by the chat owner
    pub address: String,
}

/// `ChatMemberAdministrator` — see the [official definition](https://core.telegram.org/bots/api#chatmemberadministrator).
/// Represents a chat member that has some additional privileges.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberAdministrator {
    /// The member's status in the chat, always “administrator”
    pub status: String,
    /// Information about the user
    pub user: User,
    /// True , if the bot is allowed to edit administrator privileges of that user
    pub can_be_edited: bool,
    /// True , if the user's presence in the chat is hidden
    pub is_anonymous: bool,
    /// True , if the administrator can access the chat event log, get boost list, see hidden supergroup
    /// and channel members, report spam messages, ignore slow mode, and send messages to the chat without
    /// paying Telegram Stars. Implied by any other administrator privilege.
    pub can_manage_chat: bool,
    /// True , if the administrator can delete messages of other users
    pub can_delete_messages: bool,
    /// True , if the administrator can manage video chats
    pub can_manage_video_chats: bool,
    /// True , if the administrator can restrict, ban or unban chat members, or access supergroup
    /// statistics
    pub can_restrict_members: bool,
    /// True , if the administrator can add new administrators with a subset of their own privileges or
    /// demote administrators that they have promoted, directly or indirectly (promoted by administrators
    /// that were appointed by the user)
    pub can_promote_members: bool,
    /// True , if the user is allowed to change the chat title, photo and other settings
    pub can_change_info: bool,
    /// True , if the user is allowed to invite new users to the chat
    pub can_invite_users: bool,
    /// True , if the administrator can post stories to the chat
    pub can_post_stories: bool,
    /// True , if the administrator can edit stories posted by other users, post stories to the chat page,
    /// pin chat stories, and access the chat's story archive
    pub can_edit_stories: bool,
    /// True , if the administrator can delete stories posted by other users
    pub can_delete_stories: bool,
    /// Optional . True , if the administrator can post messages in the channel, approve suggested posts,
    /// or access channel statistics; for channels only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_post_messages: Option<bool>,
    /// Optional . True , if the administrator can edit messages of other users and can pin messages; for
    /// channels only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_edit_messages: Option<bool>,
    /// Optional . True , if the user is allowed to pin messages; for groups and supergroups only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_pin_messages: Option<bool>,
    /// Optional . True , if the user is allowed to create, rename, close, and reopen forum topics; for
    /// supergroups only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_topics: Option<bool>,
    /// Optional . True , if the administrator can manage direct messages of the channel and decline
    /// suggested posts; for channels only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_direct_messages: Option<bool>,
    /// Optional . True , if the administrator can edit the tags of regular members; for groups and
    /// supergroups only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_tags: Option<bool>,
    /// True , if the administrator can manage chat welcome messages or directly send them in the case of
    /// bots
    pub can_send_welcome_messages: bool,
    /// Optional . Custom title for this user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_title: Option<String>,
}

impl Default for ChatMemberAdministrator {
    fn default() -> Self {
        Self {
            status: "administrator".to_owned(),
            user: Default::default(),
            can_be_edited: Default::default(),
            is_anonymous: Default::default(),
            can_manage_chat: Default::default(),
            can_delete_messages: Default::default(),
            can_manage_video_chats: Default::default(),
            can_restrict_members: Default::default(),
            can_promote_members: Default::default(),
            can_change_info: Default::default(),
            can_invite_users: Default::default(),
            can_post_stories: Default::default(),
            can_edit_stories: Default::default(),
            can_delete_stories: Default::default(),
            can_post_messages: None,
            can_edit_messages: None,
            can_pin_messages: None,
            can_manage_topics: None,
            can_manage_direct_messages: None,
            can_manage_tags: None,
            can_send_welcome_messages: Default::default(),
            custom_title: None,
        }
    }
}

/// `ChatMemberBanned` — see the [official definition](https://core.telegram.org/bots/api#chatmemberbanned).
/// Represents a chat member that was banned in the chat and can't return to the chat or view chat
/// messages.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberBanned {
    /// The member's status in the chat, always “kicked”
    pub status: String,
    /// Information about the user
    pub user: User,
    /// Date when restrictions will be lifted for this user; Unix time. If 0, then the user is banned
    /// forever.
    pub until_date: i64,
}

impl Default for ChatMemberBanned {
    fn default() -> Self {
        Self {
            status: "kicked".to_owned(),
            user: Default::default(),
            until_date: Default::default(),
        }
    }
}

/// `ChatMemberLeft` — see the [official definition](https://core.telegram.org/bots/api#chatmemberleft).
/// Represents a chat member that isn't currently a member of the chat, but may join it themselves.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberLeft {
    /// The member's status in the chat, always “left”
    pub status: String,
    /// Information about the user
    pub user: User,
}

impl Default for ChatMemberLeft {
    fn default() -> Self {
        Self {
            status: "left".to_owned(),
            user: Default::default(),
        }
    }
}

/// `ChatMemberMember` — see the [official definition](https://core.telegram.org/bots/api#chatmembermember).
/// Represents a chat member that has no additional privileges or restrictions.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberMember {
    /// The member's status in the chat, always “member”
    pub status: String,
    /// Optional . Tag of the member
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Information about the user
    pub user: User,
    /// Optional . Date when the user's subscription will expire; Unix time
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until_date: Option<i64>,
}

impl Default for ChatMemberMember {
    fn default() -> Self {
        Self {
            status: "member".to_owned(),
            tag: None,
            user: Default::default(),
            until_date: None,
        }
    }
}

/// `ChatMemberOwner` — see the [official definition](https://core.telegram.org/bots/api#chatmemberowner).
/// Represents a chat member that owns the chat and has all administrator privileges.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberOwner {
    /// The member's status in the chat, always “creator”
    pub status: String,
    /// Information about the user
    pub user: User,
    /// True , if the user's presence in the chat is hidden
    pub is_anonymous: bool,
    /// Optional . Custom title for this user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_title: Option<String>,
}

impl Default for ChatMemberOwner {
    fn default() -> Self {
        Self {
            status: "creator".to_owned(),
            user: Default::default(),
            is_anonymous: Default::default(),
            custom_title: None,
        }
    }
}

/// `ChatMemberRestricted` — see the [official definition](https://core.telegram.org/bots/api#chatmemberrestricted).
/// Represents a chat member that is under certain restrictions in the chat. Supergroups only.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberRestricted {
    /// The member's status in the chat, always “restricted”
    pub status: String,
    /// Optional . Tag of the member
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Information about the user
    pub user: User,
    /// True , if the user is a member of the chat at the moment of the request
    pub is_member: bool,
    /// True , if the user is allowed to send text messages, rich messages, contacts, giveaways, giveaway
    /// winners, invoices, locations and venues
    pub can_send_messages: bool,
    /// True , if the user is allowed to send audios
    pub can_send_audios: bool,
    /// True , if the user is allowed to send documents
    pub can_send_documents: bool,
    /// True , if the user is allowed to send photos
    pub can_send_photos: bool,
    /// True , if the user is allowed to send videos
    pub can_send_videos: bool,
    /// True , if the user is allowed to send video notes
    pub can_send_video_notes: bool,
    /// True , if the user is allowed to send voice notes
    pub can_send_voice_notes: bool,
    /// True , if the user is allowed to send polls and checklists
    pub can_send_polls: bool,
    /// True , if the user is allowed to send animations, games, stickers and use inline bots
    pub can_send_other_messages: bool,
    /// True , if the user is allowed to add web page previews to their messages
    pub can_add_web_page_previews: bool,
    /// True , if the user is allowed to react to messages
    pub can_react_to_messages: bool,
    /// True , if the user is allowed to edit their own tag
    pub can_edit_tag: bool,
    /// True , if the user is allowed to change the chat title, photo and other settings
    pub can_change_info: bool,
    /// True , if the user is allowed to invite new users to the chat
    pub can_invite_users: bool,
    /// True , if the user is allowed to pin messages
    pub can_pin_messages: bool,
    /// True , if the user is allowed to create forum topics
    pub can_manage_topics: bool,
    /// Date when restrictions will be lifted for this user; Unix time. If 0, then the user is restricted
    /// forever.
    pub until_date: i64,
}

impl Default for ChatMemberRestricted {
    fn default() -> Self {
        Self {
            status: "restricted".to_owned(),
            tag: None,
            user: Default::default(),
            is_member: Default::default(),
            can_send_messages: Default::default(),
            can_send_audios: Default::default(),
            can_send_documents: Default::default(),
            can_send_photos: Default::default(),
            can_send_videos: Default::default(),
            can_send_video_notes: Default::default(),
            can_send_voice_notes: Default::default(),
            can_send_polls: Default::default(),
            can_send_other_messages: Default::default(),
            can_add_web_page_previews: Default::default(),
            can_react_to_messages: Default::default(),
            can_edit_tag: Default::default(),
            can_change_info: Default::default(),
            can_invite_users: Default::default(),
            can_pin_messages: Default::default(),
            can_manage_topics: Default::default(),
            until_date: Default::default(),
        }
    }
}

/// `ChatMemberUpdated` — see the [official definition](https://core.telegram.org/bots/api#chatmemberupdated).
/// This object represents changes in the status of a chat member.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberUpdated {
    /// Chat the user belongs to
    pub chat: Chat,
    /// Performer of the action, which resulted in the change
    pub from: User,
    /// Date the change was done in Unix time
    pub date: i64,
    /// Previous information about the chat member
    pub old_chat_member: ChatMember,
    /// New information about the chat member
    pub new_chat_member: ChatMember,
    /// Optional . Chat invite link, which was used by the user to join the chat; for joining by invite
    /// link events only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invite_link: Option<ChatInviteLink>,
    /// Optional . True , if the user joined the chat after sending a direct join request without using an
    /// invite link and being approved by an administrator
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via_join_request: Option<bool>,
    /// Optional . True , if the user joined the chat via a chat folder invite link
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via_chat_folder_invite_link: Option<bool>,
}

/// `ChatOwnerChanged` — see the [official definition](https://core.telegram.org/bots/api#chatownerchanged).
/// Describes a service message about an ownership change in the chat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatOwnerChanged {
    /// The new owner of the chat
    pub new_owner: User,
}

/// `ChatOwnerLeft` — see the [official definition](https://core.telegram.org/bots/api#chatownerleft).
/// Describes a service message about the chat owner leaving the chat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatOwnerLeft {
    /// Optional . The user who will become the new owner of the chat if the previous owner does not
    /// return to the chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_owner: Option<User>,
}

/// `ChatPermissions` — see the [official definition](https://core.telegram.org/bots/api#chatpermissions).
/// Describes actions that a non-administrator user is allowed to take in a chat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatPermissions {
    /// Optional . True , if the user is allowed to send text messages, rich messages, contacts,
    /// giveaways, giveaway winners, invoices, locations and venues
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_messages: Option<bool>,
    /// Optional . True , if the user is allowed to send audios
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_audios: Option<bool>,
    /// Optional . True , if the user is allowed to send documents
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_documents: Option<bool>,
    /// Optional . True , if the user is allowed to send photos
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_photos: Option<bool>,
    /// Optional . True , if the user is allowed to send videos
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_videos: Option<bool>,
    /// Optional . True , if the user is allowed to send video notes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_video_notes: Option<bool>,
    /// Optional . True , if the user is allowed to send voice notes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_voice_notes: Option<bool>,
    /// Optional . True , if the user is allowed to send polls and checklists
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_polls: Option<bool>,
    /// Optional . True , if the user is allowed to send animations, games, stickers and use inline bots
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_other_messages: Option<bool>,
    /// Optional . True , if the user is allowed to add web page previews to their messages
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_add_web_page_previews: Option<bool>,
    /// Optional . True , if the user is allowed to react to messages. If omitted, defaults to the value
    /// of can_send_messages .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_react_to_messages: Option<bool>,
    /// Optional . True , if the user is allowed to edit their own tag. If omitted, defaults to the value
    /// of can_pin_messages .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_edit_tag: Option<bool>,
    /// Optional . True , if the user is allowed to change the chat title, photo and other settings.
    /// Ignored in public supergroups.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_change_info: Option<bool>,
    /// Optional . True , if the user is allowed to invite new users to the chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_invite_users: Option<bool>,
    /// Optional . True , if the user is allowed to pin messages. Ignored in public supergroups.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_pin_messages: Option<bool>,
    /// Optional . True , if the user is allowed to create forum topics. If omitted, defaults to the value
    /// of can_pin_messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_topics: Option<bool>,
}

/// `ChatPhoto` — see the [official definition](https://core.telegram.org/bots/api#chatphoto).
/// This object represents a chat photo.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatPhoto {
    /// File identifier of small (160x160) chat photo. This file_id can be used only for photo download
    /// and only for as long as the photo is not changed.
    pub small_file_id: String,
    /// Unique file identifier of small (160x160) chat photo, which is supposed to be the same over time
    /// and for different bots. Can't be used to download or reuse the file.
    pub small_file_unique_id: String,
    /// File identifier of big (640x640) chat photo. This file_id can be used only for photo download and
    /// only for as long as the photo is not changed.
    pub big_file_id: String,
    /// Unique file identifier of big (640x640) chat photo, which is supposed to be the same over time and
    /// for different bots. Can't be used to download or reuse the file.
    pub big_file_unique_id: String,
}

/// `ChatShared` — see the [official definition](https://core.telegram.org/bots/api#chatshared).
/// This object contains information about a chat that was shared with the bot using a
/// KeyboardButtonRequestChat button.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatShared {
    /// Identifier of the request
    pub request_id: i64,
    /// Identifier of the shared chat. This number may have more than 32 significant bits and some
    /// programming languages may have difficulty/silent defects in interpreting it. But it has at most 52
    /// significant bits, so a 64-bit integer or double-precision float type are safe for storing this
    /// identifier. The bot may not have access to the chat and could be unable to use this identifier,
    /// unless the chat is already known to the bot by some other means.
    pub chat_id: i64,
    /// Optional . Title of the chat, if the title was requested by the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional . Username of the chat, if the username was requested by the bot and available
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Optional . Available sizes of the chat photo, if the photo was requested by the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<Vec<PhotoSize>>,
}

/// `Checklist` — see the [official definition](https://core.telegram.org/bots/api#checklist).
/// Describes a checklist.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Checklist {
    /// Title of the checklist
    pub title: String,
    /// Optional . Special entities that appear in the checklist title
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_entities: Option<Vec<MessageEntity>>,
    /// List of tasks in the checklist
    pub tasks: Vec<ChecklistTask>,
    /// Optional . True , if users other than the creator of the list can add tasks to the list
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub others_can_add_tasks: Option<bool>,
    /// Optional . True , if users other than the creator of the list can mark tasks as done or not done
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub others_can_mark_tasks_as_done: Option<bool>,
}

/// `ChecklistTask` — see the [official definition](https://core.telegram.org/bots/api#checklisttask).
/// Describes a task in a checklist.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChecklistTask {
    /// Unique identifier of the task
    pub id: i64,
    /// Text of the task
    pub text: String,
    /// Optional . Special entities that appear in the task text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_entities: Option<Vec<MessageEntity>>,
    /// Optional . User that completed the task; omitted if the task wasn't completed by a user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_by_user: Option<User>,
    /// Optional . Chat that completed the task; omitted if the task wasn't completed by a chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_by_chat: Option<Chat>,
    /// Optional . Point in time (Unix timestamp) when the task was completed; 0 if the task wasn't
    /// completed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completion_date: Option<i64>,
}

/// `ChecklistTasksAdded` — see the [official definition](https://core.telegram.org/bots/api#checklisttasksadded).
/// Describes a service message about tasks added to a checklist.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChecklistTasksAdded {
    /// Optional . Message containing the checklist to which the tasks were added. Note that the Message
    /// object in this field will not contain the reply_to_message field even if it itself is a reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_message: Option<Box<Message>>,
    /// List of tasks added to the checklist
    pub tasks: Vec<ChecklistTask>,
}

/// `ChecklistTasksDone` — see the [official definition](https://core.telegram.org/bots/api#checklisttasksdone).
/// Describes a service message about checklist tasks marked as done or not done.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChecklistTasksDone {
    /// Optional . Message containing the checklist whose tasks were marked as done or not done. Note that
    /// the Message object in this field will not contain the reply_to_message field even if it itself is
    /// a reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_message: Option<Box<Message>>,
    /// Optional . Identifiers of the tasks that were marked as done
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marked_as_done_task_ids: Option<Vec<i64>>,
    /// Optional . Identifiers of the tasks that were marked as not done
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marked_as_not_done_task_ids: Option<Vec<i64>>,
}

/// `ChosenInlineResult` — see the [official definition](https://core.telegram.org/bots/api#choseninlineresult).
/// Represents a result of an inline query that was chosen by the user and sent to their chat partner.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChosenInlineResult {
    /// The unique identifier for the result that was chosen
    pub result_id: String,
    /// The user that chose the result
    pub from: User,
    /// Optional . Sender location, only for bots that require user location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
    /// Optional . Identifier of the sent inline message. Available only if there is an inline keyboard
    /// attached to the message. Will be also received in callback queries and can be used to edit the
    /// message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
    /// The query that was used to obtain the result
    pub query: String,
}

/// `Community` — see the [official definition](https://core.telegram.org/bots/api#community).
/// Represents a community (a group of chats).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Community {
    /// Unique identifier for this community. This number may have more than 32 significant bits and some
    /// programming languages may have difficulty/silent defects in interpreting it. But it has at most 52
    /// significant bits, so a signed 64-bit integer or double-precision float type are safe for storing
    /// this identifier.
    pub id: i64,
    /// Name of the community
    pub name: String,
}

/// `CommunityChatAdded` — see the [official definition](https://core.telegram.org/bots/api#communitychatadded).
/// Describes a service message about a chat or a bot being added to a community.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CommunityChatAdded {
    /// The new community to which the chat or the bot belongs
    pub community: Community,
}

/// `CommunityChatJoined` — see the [official definition](https://core.telegram.org/bots/api#communitychatjoined).
/// Describes a service message about a chat being joined by a user from a community.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CommunityChatJoined {
    /// The community from which the chat was joined
    pub community: Community,
}

/// `CommunityChatRemoved` — see the [official definition](https://core.telegram.org/bots/api#communitychatremoved).
/// Describes a service message about a chat or a bot being removed from a community. Currently holds
/// no information.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CommunityChatRemoved {}

/// `Contact` — see the [official definition](https://core.telegram.org/bots/api#contact).
/// This object represents a phone contact.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Contact {
    /// Contact's phone number
    pub phone_number: String,
    /// Contact's first name
    pub first_name: String,
    /// Optional . Contact's last name
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Optional . Contact's user identifier in Telegram. This number may have more than 32 significant
    /// bits and some programming languages may have difficulty/silent defects in interpreting it. But it
    /// has at most 52 significant bits, so a 64-bit integer or double-precision float type are safe for
    /// storing this identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<i64>,
    /// Optional . Additional data about the contact in the form of a vCard
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vcard: Option<String>,
}

/// `CopyTextButton` — see the [official definition](https://core.telegram.org/bots/api#copytextbutton).
/// This object represents an inline keyboard button that copies specified text to the clipboard.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CopyTextButton {
    /// The text to be copied to the clipboard; 1-256 characters
    pub text: String,
}

/// `Dice` — see the [official definition](https://core.telegram.org/bots/api#dice).
/// This object represents an animated emoji that displays a random value.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Dice {
    /// Emoji on which the dice throw animation is based
    pub emoji: String,
    /// Value of the dice, 1-6 for “ ”, “ ” and “ ” base emoji, 1-5 for “ ” and “ ” base emoji, 1-64 for “
    /// ” base emoji
    pub value: i64,
}

/// `DirectMessagePriceChanged` — see the [official definition](https://core.telegram.org/bots/api#directmessagepricechanged).
/// Describes a service message about a change in the price of direct messages sent to a channel chat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DirectMessagePriceChanged {
    /// True , if direct messages are enabled for the channel chat; False otherwise
    pub are_direct_messages_enabled: bool,
    /// Optional . The new number of Telegram Stars that must be paid by users for each direct message
    /// sent to the channel. Does not apply to users who have been exempted by administrators. Defaults to
    /// 0\.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direct_message_star_count: Option<i64>,
}

/// `DirectMessagesTopic` — see the [official definition](https://core.telegram.org/bots/api#directmessagestopic).
/// Describes a topic of a direct messages chat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DirectMessagesTopic {
    /// Unique identifier of the topic. This number may have more than 32 significant bits and some
    /// programming languages may have difficulty/silent defects in interpreting it. But it has at most 52
    /// significant bits, so a 64-bit integer or double-precision float type are safe for storing this
    /// identifier.
    pub topic_id: i64,
    /// Optional . Information about the user that created the topic. Currently, it is always present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
}

/// `DisabledButton` — see the [official definition](https://core.telegram.org/bots/api#disabledbutton).
/// This object represents a disabled button which does nothing. Currently holds no information.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DisabledButton {}

/// `Document` — see the [official definition](https://core.telegram.org/bots/api#document).
/// This object represents a general file (as opposed to photos , voice messages and audio files ).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Document {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different
    /// bots. Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Optional . Document thumbnail as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<PhotoSize>,
    /// Optional . Original filename as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// Optional . MIME type of the file as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// Optional . File size in bytes. It can be bigger than 2^31 and some programming languages may have
    /// difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed
    /// 64-bit integer or double-precision float type are safe for storing this value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}

/// `EncryptedCredentials` — see the [official definition](https://core.telegram.org/bots/api#encryptedcredentials).
/// Describes data required for decrypting and authenticating EncryptedPassportElement . See the
/// Telegram Passport Documentation for a complete description of the data decryption and
/// authentication processes.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EncryptedCredentials {
    /// Base64-encoded encrypted JSON-serialized data with unique user's payload, data hashes and secrets
    /// required for EncryptedPassportElement decryption and authentication
    pub data: String,
    /// Base64-encoded data hash for data authentication
    pub hash: String,
    /// Base64-encoded secret, encrypted with the bot's public RSA key, required for data decryption
    pub secret: String,
}

/// `EncryptedPassportElement` — see the [official definition](https://core.telegram.org/bots/api#encryptedpassportelement).
/// Describes documents or other Telegram Passport elements shared with the bot by the user.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EncryptedPassportElement {
    /// Element type. One of “personal_details”, “passport”, “driver_license”, “identity_card”,
    /// “internal_passport”, “address”, “utility_bill”, “bank_statement”, “rental_agreement”,
    /// “passport_registration”, “temporary_registration”, “phone_number”, “email”.
    pub r#type: String,
    /// Optional . Base64-encoded encrypted Telegram Passport element data provided by the user; available
    /// only for “personal_details”, “passport”, “driver_license”, “identity_card”, “internal_passport”
    /// and “address” types. Can be decrypted and verified using the accompanying EncryptedCredentials .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    /// Optional . User's verified phone number; available only for “phone_number” type
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Optional . User's verified email address; available only for “email” type
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Optional . Array of encrypted files with documents provided by the user; available only for
    /// “utility_bill”, “bank_statement”, “rental_agreement”, “passport_registration” and
    /// “temporary_registration” types. Files can be decrypted and verified using the accompanying
    /// EncryptedCredentials .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<PassportFile>>,
    /// Optional . Encrypted file with the front side of the document, provided by the user; available
    /// only for “passport”, “driver_license”, “identity_card” and “internal_passport”. The file can be
    /// decrypted and verified using the accompanying EncryptedCredentials .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub front_side: Option<PassportFile>,
    /// Optional . Encrypted file with the reverse side of the document, provided by the user; available
    /// only for “driver_license” and “identity_card”. The file can be decrypted and verified using the
    /// accompanying EncryptedCredentials .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reverse_side: Option<PassportFile>,
    /// Optional . Encrypted file with the selfie of the user holding a document, provided by the user;
    /// available if requested for “passport”, “driver_license”, “identity_card” and “internal_passport”.
    /// The file can be decrypted and verified using the accompanying EncryptedCredentials .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selfie: Option<PassportFile>,
    /// Optional . Array of encrypted files with translated versions of documents provided by the user;
    /// available if requested for “passport”, “driver_license”, “identity_card”, “internal_passport”,
    /// “utility_bill”, “bank_statement”, “rental_agreement”, “passport_registration” and
    /// “temporary_registration” types. Files can be decrypted and verified using the accompanying
    /// EncryptedCredentials .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translation: Option<Vec<PassportFile>>,
    /// Base64-encoded element hash for using in PassportElementErrorUnspecified
    pub hash: String,
}

/// `EphemeralMessageParameters` — see the [official definition](https://core.telegram.org/bots/api#ephemeralmessageparameters).
/// Field Type Description receiver_user_id Integer Identifier of the user who will receive the
/// message. It is not guaranteed that the user will receive the message, especially if they are
/// offline. See here for more details. callback_query_id String Optional . Identifier of the callback
/// query which triggered the message, if any replace_callback_query_message Boolean Optional . Pass
/// True if the ephemeral message must be shown in place of the original message. Must be False for
/// callback queries from ephemeral messages, which must be edited using regular editEphemeralMessage…
/// methods.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EphemeralMessageParameters {
    /// Identifier of the user who will receive the message. It is not guaranteed that the user will
    /// receive the message, especially if they are offline. See here for more details.
    pub receiver_user_id: i64,
    /// Optional . Identifier of the callback query which triggered the message, if any
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_query_id: Option<String>,
    /// Optional . Pass True if the ephemeral message must be shown in place of the original message. Must
    /// be False for callback queries from ephemeral messages, which must be edited using regular
    /// editEphemeralMessage… methods.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replace_callback_query_message: Option<bool>,
}

/// `ExternalReplyInfo` — see the [official definition](https://core.telegram.org/bots/api#externalreplyinfo).
/// This object contains information about a message that is being replied to, which may come from
/// another chat or forum topic.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExternalReplyInfo {
    /// Origin of the message replied to by the given message
    pub origin: MessageOrigin,
    /// Optional . Chat the original message belongs to. Available only if the chat is a supergroup or a
    /// channel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat: Option<Chat>,
    /// Optional . Unique message identifier inside the original chat. Available only if the original chat
    /// is a supergroup or a channel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_id: Option<i64>,
    /// Optional . Options used for link preview generation for the original message, if it is a text
    /// message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_preview_options: Option<LinkPreviewOptions>,
    /// Optional . Message is an animation, information about the animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<Animation>,
    /// Optional . Message is an audio file, information about the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<Audio>,
    /// Optional . Message is a general file, information about the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<Document>,
    /// Optional . Message is a live photo, information about the live photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_photo: Option<LivePhoto>,
    /// Optional . Message contains paid media; information about the paid media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_media: Option<PaidMediaInfo>,
    /// Optional . Message is a photo, available sizes of the photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<Vec<PhotoSize>>,
    /// Optional . Message is a sticker, information about the sticker
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sticker: Option<Sticker>,
    /// Optional . Message is a forwarded story
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<Story>,
    /// Optional . Message is a video, information about the video
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<Video>,
    /// Optional . Message is a video note , information about the video message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_note: Option<VideoNote>,
    /// Optional . Message is a voice message, information about the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<Voice>,
    /// Optional . True , if the message media is covered by a spoiler animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_media_spoiler: Option<bool>,
    /// Optional . Message is a checklist
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist: Option<Checklist>,
    /// Optional . Message is a shared contact, information about the contact
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact: Option<Contact>,
    /// Optional . Message is a dice with random value
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dice: Option<Dice>,
    /// Optional . Message is a game, information about the game. More about games »
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<Game>,
    /// Optional . Message is a scheduled giveaway, information about the giveaway
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway: Option<Giveaway>,
    /// Optional . A giveaway with public winners was completed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway_winners: Option<GiveawayWinners>,
    /// Optional . Message is an invoice for a payment , information about the invoice. More about
    /// payments »
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoice: Option<Invoice>,
    /// Optional . Message is a shared location, information about the location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
    /// Optional . Message is a native poll, information about the poll
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll: Option<Poll>,
    /// Optional . Message is a venue, information about the venue
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub venue: Option<Venue>,
}

/// `File` — see the [official definition](https://core.telegram.org/bots/api#file).
/// This object represents a file ready to be downloaded. The file can be downloaded via the link
/// https://api.telegram.org/file/bot<token>/<file_path> . It is guaranteed that the link will be
/// valid for at least 1 hour. When the link expires, a new one can be requested by calling getFile .
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct File {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different
    /// bots. Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Optional . File size in bytes. It can be bigger than 2^31 and some programming languages may have
    /// difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed
    /// 64-bit integer or double-precision float type are safe for storing this value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
    /// Optional . File path. Use https://api.telegram.org/file/bot<token>/<file_path> to get the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_path: Option<String>,
}

/// `ForceReply` — see the [official definition](https://core.telegram.org/bots/api#forcereply).
/// Upon receiving a message with this object, Telegram clients will display a reply interface to the
/// user (act as if the user has selected the bot's message and tapped 'Reply'). This can be extremely
/// useful if you want to create user-friendly step-by-step interfaces without having to sacrifice
/// privacy mode . Not supported in channels and for messages sent on behalf of a user account.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForceReply {
    /// Shows reply interface to the user, as if they had manually selected the bot's message and tapped
    /// 'Reply'
    pub force_reply: bool,
    /// Optional . The placeholder to be shown in the input field when the reply is active; 1-64
    /// characters
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_field_placeholder: Option<String>,
    /// Optional . Use this parameter if you want to force reply from specific users only. Targets: 1)
    /// users that are @mentioned in the text of the Message object; 2) if the bot's message is a reply to
    /// a message in the same chat and forum topic, sender of the original message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selective: Option<bool>,
}

/// `ForumTopic` — see the [official definition](https://core.telegram.org/bots/api#forumtopic).
/// This object represents a forum topic.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumTopic {
    /// Unique identifier of the forum topic
    pub message_thread_id: i64,
    /// Name of the topic
    pub name: String,
    /// Color of the topic icon in RGB format
    pub icon_color: i64,
    /// Optional . Unique identifier of the custom emoji shown as the topic icon
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_custom_emoji_id: Option<String>,
    /// Optional . True , if the name of the topic wasn't specified explicitly by its creator and likely
    /// needs to be changed by the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_name_implicit: Option<bool>,
}

/// `ForumTopicClosed` — see the [official definition](https://core.telegram.org/bots/api#forumtopicclosed).
/// This object represents a service message about a forum topic closed in the chat. Currently holds
/// no information.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumTopicClosed {}

/// `ForumTopicCreated` — see the [official definition](https://core.telegram.org/bots/api#forumtopiccreated).
/// This object represents a service message about a new forum topic created in the chat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumTopicCreated {
    /// Name of the topic
    pub name: String,
    /// Color of the topic icon in RGB format
    pub icon_color: i64,
    /// Optional . Unique identifier of the custom emoji shown as the topic icon
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_custom_emoji_id: Option<String>,
    /// Optional . True , if the name of the topic wasn't specified explicitly by its creator and likely
    /// needs to be changed by the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_name_implicit: Option<bool>,
}

/// `ForumTopicEdited` — see the [official definition](https://core.telegram.org/bots/api#forumtopicedited).
/// This object represents a service message about an edited forum topic.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumTopicEdited {
    /// Optional . New name of the topic, if it was edited
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Optional . New identifier of the custom emoji shown as the topic icon, if it was edited; an empty
    /// string if the icon was removed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_custom_emoji_id: Option<String>,
}

/// `ForumTopicReopened` — see the [official definition](https://core.telegram.org/bots/api#forumtopicreopened).
/// This object represents a service message about a forum topic reopened in the chat. Currently holds
/// no information.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumTopicReopened {}

/// `Game` — see the [official definition](https://core.telegram.org/bots/api#game).
/// This object represents a game. Use BotFather to create and edit games, their short names will act
/// as unique identifiers.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Game {
    /// Title of the game
    pub title: String,
    /// Description of the game
    pub description: String,
    /// Photo that will be displayed in the game message in chats
    pub photo: Vec<PhotoSize>,
    /// Optional . Brief description of the game or high scores included in the game message. Can be
    /// automatically edited to include current high scores for the game when the bot calls setGameScore ,
    /// or manually edited using editMessageText . 0-4096 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Optional . Special entities that appear in text , such as usernames, URLs, bot commands, etc.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_entities: Option<Vec<MessageEntity>>,
    /// Optional . Animation that will be displayed in the game message in chats. Upload via BotFather .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<Animation>,
}

/// `GameHighScore` — see the [official definition](https://core.telegram.org/bots/api#gamehighscore).
/// This object represents one row of the high scores table for a game.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GameHighScore {
    /// Position in high score table for the game
    pub position: i64,
    /// User
    pub user: User,
    /// Score
    pub score: i64,
}

/// `GeneralForumTopicHidden` — see the [official definition](https://core.telegram.org/bots/api#generalforumtopichidden).
/// This object represents a service message about General forum topic hidden in the chat. Currently
/// holds no information.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GeneralForumTopicHidden {}

/// `GeneralForumTopicUnhidden` — see the [official definition](https://core.telegram.org/bots/api#generalforumtopicunhidden).
/// This object represents a service message about General forum topic unhidden in the chat. Currently
/// holds no information.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GeneralForumTopicUnhidden {}

/// `Gift` — see the [official definition](https://core.telegram.org/bots/api#gift).
/// This object represents a gift that can be sent by the bot.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Gift {
    /// Unique identifier of the gift
    pub id: String,
    /// The sticker that represents the gift
    pub sticker: Sticker,
    /// The number of Telegram Stars that must be paid to send the sticker
    pub star_count: i64,
    /// Optional . The number of Telegram Stars that must be paid to upgrade the gift to a unique one
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upgrade_star_count: Option<i64>,
    /// Optional . True , if the gift can only be purchased by Telegram Premium subscribers
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_premium: Option<bool>,
    /// Optional . True , if the gift can be used (after being upgraded) to customize a user's appearance
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_colors: Option<bool>,
    /// Optional . The total number of gifts of this type that can be sent by all users; for limited gifts
    /// only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
    /// Optional . The number of remaining gifts of this type that can be sent by all users; for limited
    /// gifts only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remaining_count: Option<i64>,
    /// Optional . The total number of gifts of this type that can be sent by the bot; for limited gifts
    /// only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub personal_total_count: Option<i64>,
    /// Optional . The number of remaining gifts of this type that can be sent by the bot; for limited
    /// gifts only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub personal_remaining_count: Option<i64>,
    /// Optional . Background of the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<GiftBackground>,
    /// Optional . The total number of different unique gifts that can be obtained by upgrading the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_gift_variant_count: Option<i64>,
    /// Optional . Information about the chat that published the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher_chat: Option<Chat>,
}

/// `GiftBackground` — see the [official definition](https://core.telegram.org/bots/api#giftbackground).
/// This object describes the background of a gift.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GiftBackground {
    /// Center color of the background in RGB format
    pub center_color: i64,
    /// Edge color of the background in RGB format
    pub edge_color: i64,
    /// Text color of the background in RGB format
    pub text_color: i64,
}

/// `GiftInfo` — see the [official definition](https://core.telegram.org/bots/api#giftinfo).
/// Describes a service message about a regular gift that was sent or received.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GiftInfo {
    /// Information about the gift
    pub gift: Gift,
    /// Optional . Unique identifier of the received gift for the bot; only present for gifts received on
    /// behalf of business accounts
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owned_gift_id: Option<String>,
    /// Optional . Number of Telegram Stars that can be claimed by the receiver by converting the gift;
    /// omitted if conversion to Telegram Stars is impossible
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub convert_star_count: Option<i64>,
    /// Optional . Number of Telegram Stars that were prepaid for the ability to upgrade the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prepaid_upgrade_star_count: Option<i64>,
    /// Optional . True , if the gift's upgrade was purchased after the gift was sent
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_upgrade_separate: Option<bool>,
    /// Optional . True , if the gift can be upgraded to a unique gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_be_upgraded: Option<bool>,
    /// Optional . Text of the message that was added to the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Optional . Special entities that appear in the text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<MessageEntity>>,
    /// Optional . True , if the sender and gift text are shown only to the gift receiver; otherwise,
    /// everyone will be able to see them
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_private: Option<bool>,
    /// Optional . Unique number reserved for this gift when upgraded. See the number field in UniqueGift
    /// .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_gift_number: Option<i64>,
}

/// `Gifts` — see the [official definition](https://core.telegram.org/bots/api#gifts).
/// This object represent a list of gifts.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Gifts {
    /// The list of gifts
    pub gifts: Vec<Gift>,
}

/// `Giveaway` — see the [official definition](https://core.telegram.org/bots/api#giveaway).
/// This object represents a message about a scheduled giveaway.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Giveaway {
    /// The list of chats which the user must join to participate in the giveaway
    pub chats: Vec<Chat>,
    /// Point in time (Unix timestamp) when winners of the giveaway will be selected
    pub winners_selection_date: i64,
    /// The number of users which are supposed to be selected as winners of the giveaway
    pub winner_count: i64,
    /// Optional . True , if only users who join the chats after the giveaway started should be eligible
    /// to win
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only_new_members: Option<bool>,
    /// Optional . True , if the list of giveaway winners will be visible to everyone
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_public_winners: Option<bool>,
    /// Optional . Description of additional giveaway prize
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prize_description: Option<String>,
    /// Optional . A list of two-letter ISO 3166-1 alpha-2 country codes indicating the countries from
    /// which eligible users for the giveaway must come. If empty, then all users can participate in the
    /// giveaway. Users with a phone number that was bought on Fragment can always participate in
    /// giveaways.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country_codes: Option<Vec<String>>,
    /// Optional . The number of Telegram Stars to be split between giveaway winners; for Telegram Star
    /// giveaways only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prize_star_count: Option<i64>,
    /// Optional . The number of months the Telegram Premium subscription won from the giveaway will be
    /// active for; for Telegram Premium giveaways only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub premium_subscription_month_count: Option<i64>,
}

/// `GiveawayCompleted` — see the [official definition](https://core.telegram.org/bots/api#giveawaycompleted).
/// This object represents a service message about the completion of a giveaway without public
/// winners.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GiveawayCompleted {
    /// Number of winners in the giveaway
    pub winner_count: i64,
    /// Optional . Number of undistributed prizes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unclaimed_prize_count: Option<i64>,
    /// Optional . Message with the giveaway that was completed, if it wasn't deleted
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway_message: Option<Box<Message>>,
    /// Optional . True , if the giveaway is a Telegram Star giveaway. Otherwise, currently, the giveaway
    /// is a Telegram Premium giveaway.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_star_giveaway: Option<bool>,
}

/// `GiveawayCreated` — see the [official definition](https://core.telegram.org/bots/api#giveawaycreated).
/// This object represents a service message about the creation of a scheduled giveaway.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GiveawayCreated {
    /// Optional . The number of Telegram Stars to be split between giveaway winners; for Telegram Star
    /// giveaways only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prize_star_count: Option<i64>,
}

/// `GiveawayWinners` — see the [official definition](https://core.telegram.org/bots/api#giveawaywinners).
/// This object represents a message about the completion of a giveaway with public winners.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GiveawayWinners {
    /// The chat that created the giveaway
    pub chat: Chat,
    /// Identifier of the message with the giveaway in the chat
    pub giveaway_message_id: i64,
    /// Point in time (Unix timestamp) when winners of the giveaway were selected
    pub winners_selection_date: i64,
    /// Total number of winners in the giveaway
    pub winner_count: i64,
    /// List of up to 100 winners of the giveaway
    pub winners: Vec<User>,
    /// Optional . The number of other chats the user had to join in order to be eligible for the giveaway
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub additional_chat_count: Option<i64>,
    /// Optional . The number of Telegram Stars that were split between giveaway winners; for Telegram
    /// Star giveaways only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prize_star_count: Option<i64>,
    /// Optional . The number of months the Telegram Premium subscription won from the giveaway will be
    /// active for; for Telegram Premium giveaways only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub premium_subscription_month_count: Option<i64>,
    /// Optional . Number of undistributed prizes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unclaimed_prize_count: Option<i64>,
    /// Optional . True , if only users who had joined the chats after the giveaway started were eligible
    /// to win
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only_new_members: Option<bool>,
    /// Optional . True , if the giveaway was canceled because the payment for it was refunded
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub was_refunded: Option<bool>,
    /// Optional . Description of additional giveaway prize
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prize_description: Option<String>,
}

/// `InaccessibleMessage` — see the [official definition](https://core.telegram.org/bots/api#inaccessiblemessage).
/// This object describes a message that was deleted or is otherwise inaccessible to the bot.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InaccessibleMessage {
    /// Chat the message belonged to
    pub chat: Chat,
    /// Unique message identifier inside the chat
    pub message_id: i64,
    /// Always 0. The field can be used to differentiate regular and inaccessible messages.
    pub date: i64,
}

/// `InlineKeyboardButton` — see the [official definition](https://core.telegram.org/bots/api#inlinekeyboardbutton).
/// This object represents one button of an inline keyboard. Exactly one of the fields other than text
/// , icon_custom_emoji_id , and style must be used to specify the type of the button.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InlineKeyboardButton {
    /// Label text on the button
    pub text: String,
    /// Optional . Unique identifier of the custom emoji shown before the text of the button. Can only be
    /// used by bots that purchased additional usernames on Fragment or in the messages directly sent by
    /// the bot to private, group and supergroup chats if the owner of the bot has a Telegram Premium
    /// subscription.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_custom_emoji_id: Option<String>,
    /// Optional . Style of the button. Must be one of “danger” (red), “success” (green) or “primary”
    /// (blue). If omitted, then an app-specific style is used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// Optional . HTTP or tg:// URL to be opened when the button is pressed. Links tg://user?id=<user_id>
    /// can be used to mention a user by their identifier without using a username, if this is allowed by
    /// their privacy settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Optional . Data to be sent in a callback query to the bot when the button is pressed, 1-64 bytes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_data: Option<String>,
    /// Optional . Description of the Web App that will be launched when the user presses the button. The
    /// Web App will be able to send an arbitrary message on behalf of the user using the method
    /// answerWebAppQuery . Available only in private chats between a user and the bot. Not supported for
    /// messages sent on behalf of a business account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_app: Option<WebAppInfo>,
    /// Optional . An HTTPS URL used to automatically authorize the user. Can be used as a replacement for
    /// the Telegram Login Widget . Not supported for ephemeral messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login_url: Option<LoginUrl>,
    /// Optional . If set, pressing the button will prompt the user to select one of their chats, open
    /// that chat and insert the bot's username and the specified inline query in the input field. May be
    /// empty, in which case just the bot's username will be inserted. Not supported for messages sent in
    /// channel direct messages chats and on behalf of a business account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch_inline_query: Option<String>,
    /// Optional . If set, pressing the button will insert the bot's username and the specified inline
    /// query in the current chat's input field. May be empty, in which case only the bot's username will
    /// be inserted. This offers a quick way for the user to open your bot in inline mode in the same chat
    /// \- good for selecting something from multiple options. Not supported in channels and for messages
    /// sent in channel direct messages chats and on behalf of a business account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch_inline_query_current_chat: Option<String>,
    /// Optional . If set, pressing the button will prompt the user to select one of their chats of the
    /// specified type, open that chat and insert the bot's username and the specified inline query in the
    /// input field. Not supported for messages sent in channel direct messages chats and on behalf of a
    /// business account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch_inline_query_chosen_chat: Option<SwitchInlineQueryChosenChat>,
    /// Optional . Description of the button that copies the specified text to the clipboard
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_text: Option<CopyTextButton>,
    /// Optional . Description of the game that will be launched when the user presses the button. NOTE:
    /// This type of button must always be the first button in the first row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_game: Option<CallbackGame>,
    /// Optional . Specify True , to send a Pay button . Substrings “ ” and “XTR” in the buttons's text
    /// will be replaced with a Telegram Star icon. NOTE: This type of button must always be the first
    /// button in the first row and can only be used in invoice messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pay: Option<bool>,
    /// Optional . If set, then the button is disabled and does nothing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled: Option<DisabledButton>,
}

/// `InlineKeyboardMarkup` — see the [official definition](https://core.telegram.org/bots/api#inlinekeyboardmarkup).
/// This object represents an inline keyboard that appears right next to the message it belongs to.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InlineKeyboardMarkup {
    /// Array of button rows, each represented by an Array of InlineKeyboardButton objects
    pub inline_keyboard: Vec<Vec<InlineKeyboardButton>>,
    /// Optional . Pass True if the reply interface must be shown to the user, as if they had manually
    /// selected the bot's message and tapped 'Reply'. The value of the field can't be changed when the
    /// inline keyboard is edited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub force_reply: Option<bool>,
}

/// `InlineQuery` — see the [official definition](https://core.telegram.org/bots/api#inlinequery).
/// This object represents an incoming inline query. When the user sends an empty query, your bot
/// could return some default or trending results.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InlineQuery {
    /// Unique identifier for this query
    pub id: String,
    /// Sender
    pub from: User,
    /// Text of the query (up to 256 characters)
    pub query: String,
    /// Offset of the results to be returned, can be controlled by the bot
    pub offset: String,
    /// Optional . Type of the chat from which the inline query was sent. Can be either “sender” for a
    /// private chat with the inline query sender, “private”, “group”, “supergroup”, or “channel”. The
    /// chat type should be always known for requests sent from official clients and most third-party
    /// clients, unless the request was sent from a secret chat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_type: Option<String>,
    /// Optional . Sender location, only for bots that request user location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
}

/// `InlineQueryResultArticle` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultarticle).
/// Represents a link to an article or web page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultArticle {
    /// Type of the result, must be article
    pub r#type: String,
    /// Unique identifier for this result, 1-64 Bytes
    pub id: String,
    /// Title of the result
    pub title: String,
    /// Content of the message to be sent
    pub input_message_content: InputMessageContent,
    /// Optional . Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional . URL of the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Optional . Short description of the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional . Url of the thumbnail for the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// Optional . Thumbnail width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_width: Option<i64>,
    /// Optional . Thumbnail height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_height: Option<i64>,
}

/// `InlineQueryResultAudio` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultaudio).
/// Represents a link to an MP3 audio file. By default, this audio file will be sent by the user.
/// Alternatively, you can use input_message_content to send a message with the specified content
/// instead of the audio.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultAudio {
    /// Type of the result, must be audio
    pub r#type: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid URL for the audio file
    pub audio_url: String,
    /// Title
    pub title: String,
    /// Optional . Caption, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the audio caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . Performer
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performer: Option<String>,
    /// Optional . Audio duration in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_duration: Option<i64>,
    /// Optional . Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional . Content of the message to be sent instead of the audio
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<InputMessageContent>,
}

impl Default for InlineQueryResultAudio {
    fn default() -> Self {
        Self {
            r#type: "audio".to_owned(),
            id: Default::default(),
            audio_url: Default::default(),
            title: Default::default(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            performer: None,
            audio_duration: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// `InlineQueryResultCachedAudio` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio).
/// Represents a link to an MP3 audio file stored on the Telegram servers. By default, this audio file
/// will be sent by the user. Alternatively, you can use input_message_content to send a message with
/// the specified content instead of the audio.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedAudio {
    /// Type of the result, must be audio
    pub r#type: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid file identifier for the audio file
    pub audio_file_id: String,
    /// Optional . Caption, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the audio caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional . Content of the message to be sent instead of the audio
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<InputMessageContent>,
}

impl Default for InlineQueryResultCachedAudio {
    fn default() -> Self {
        Self {
            r#type: "audio".to_owned(),
            id: Default::default(),
            audio_file_id: Default::default(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// `InlineQueryResultCachedDocument` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument).
/// Represents a link to a file stored on the Telegram servers. By default, this file will be sent by
/// the user with an optional caption. Alternatively, you can use input_message_content to send a
/// message with the specified content instead of the file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedDocument {
    /// Type of the result, must be document
    pub r#type: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// Title for the result
    pub title: String,
    /// A valid file identifier for the file
    pub document_file_id: String,
    /// Optional . Short description of the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional . Caption of the document to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the document caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional . Content of the message to be sent instead of the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<InputMessageContent>,
}

impl Default for InlineQueryResultCachedDocument {
    fn default() -> Self {
        Self {
            r#type: "document".to_owned(),
            id: Default::default(),
            title: Default::default(),
            document_file_id: Default::default(),
            description: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// `InlineQueryResultCachedGif` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultcachedgif).
/// Represents a link to an animated GIF file stored on the Telegram servers. By default, this
/// animated GIF file will be sent by the user with an optional caption. Alternatively, you can use
/// input_message_content to send a message with specified content instead of the animation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedGif {
    /// Type of the result, must be gif
    pub r#type: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid file identifier for the GIF file
    pub gif_file_id: String,
    /// Optional . Title for the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional . Caption of the GIF file to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the caption. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional . Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional . Content of the message to be sent instead of the GIF animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<InputMessageContent>,
}

impl Default for InlineQueryResultCachedGif {
    fn default() -> Self {
        Self {
            r#type: "gif".to_owned(),
            id: Default::default(),
            gif_file_id: Default::default(),
            title: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// `InlineQueryResultCachedMpeg4Gif` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif).
/// Represents a link to a video animation (H.264/MPEG-4 AVC video without sound) stored on the
/// Telegram servers. By default, this animated MPEG-4 file will be sent by the user with an optional
/// caption. Alternatively, you can use input_message_content to send a message with the specified
/// content instead of the animation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedMpeg4Gif {
    /// Type of the result, must be mpeg4_gif
    pub r#type: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid file identifier for the MPEG4 file
    pub mpeg4_file_id: String,
    /// Optional . Title for the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional . Caption of the MPEG-4 file to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the caption. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional . Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional . Content of the message to be sent instead of the video animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<InputMessageContent>,
}

impl Default for InlineQueryResultCachedMpeg4Gif {
    fn default() -> Self {
        Self {
            r#type: "mpeg4_gif".to_owned(),
            id: Default::default(),
            mpeg4_file_id: Default::default(),
            title: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// `InlineQueryResultCachedPhoto` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto).
/// Represents a link to a photo stored on the Telegram servers. By default, this photo will be sent
/// by the user with an optional caption. Alternatively, you can use input_message_content to send a
/// message with the specified content instead of the photo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedPhoto {
    /// Type of the result, must be photo
    pub r#type: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid file identifier of the photo
    pub photo_file_id: String,
    /// Optional . Title for the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional . Short description of the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional . Caption of the photo to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the photo caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional . Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional . Content of the message to be sent instead of the photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<InputMessageContent>,
}

impl Default for InlineQueryResultCachedPhoto {
    fn default() -> Self {
        Self {
            r#type: "photo".to_owned(),
            id: Default::default(),
            photo_file_id: Default::default(),
            title: None,
            description: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// `InlineQueryResultCachedSticker` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultcachedsticker).
/// Represents a link to a sticker stored on the Telegram servers. By default, this sticker will be
/// sent by the user. Alternatively, you can use input_message_content to send a message with the
/// specified content instead of the sticker.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedSticker {
    /// Type of the result, must be sticker
    pub r#type: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid file identifier of the sticker
    pub sticker_file_id: String,
    /// Optional . Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional . Content of the message to be sent instead of the sticker
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<InputMessageContent>,
}

impl Default for InlineQueryResultCachedSticker {
    fn default() -> Self {
        Self {
            r#type: "sticker".to_owned(),
            id: Default::default(),
            sticker_file_id: Default::default(),
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// `InlineQueryResultCachedVideo` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo).
/// Represents a link to a video file stored on the Telegram servers. By default, this video file will
/// be sent by the user with an optional caption. Alternatively, you can use input_message_content to
/// send a message with the specified content instead of the video.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedVideo {
    /// Type of the result, must be video
    pub r#type: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid file identifier for the video file
    pub video_file_id: String,
    /// Title for the result
    pub title: String,
    /// Optional . Short description of the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional . Caption of the video to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the video caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional . Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional . Content of the message to be sent instead of the video
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<InputMessageContent>,
}

impl Default for InlineQueryResultCachedVideo {
    fn default() -> Self {
        Self {
            r#type: "video".to_owned(),
            id: Default::default(),
            video_file_id: Default::default(),
            title: Default::default(),
            description: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// `InlineQueryResultCachedVoice` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice).
/// Represents a link to a voice message stored on the Telegram servers. By default, this voice
/// message will be sent by the user. Alternatively, you can use input_message_content to send a
/// message with the specified content instead of the voice message.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedVoice {
    /// Type of the result, must be voice
    pub r#type: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid file identifier for the voice message
    pub voice_file_id: String,
    /// Voice message title
    pub title: String,
    /// Optional . Caption, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the voice message caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional . Content of the message to be sent instead of the voice message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<InputMessageContent>,
}

impl Default for InlineQueryResultCachedVoice {
    fn default() -> Self {
        Self {
            r#type: "voice".to_owned(),
            id: Default::default(),
            voice_file_id: Default::default(),
            title: Default::default(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// `InlineQueryResultContact` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultcontact).
/// Represents a contact with a phone number. By default, this contact will be sent by the user.
/// Alternatively, you can use input_message_content to send a message with the specified content
/// instead of the contact.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultContact {
    /// Type of the result, must be contact
    pub r#type: String,
    /// Unique identifier for this result, 1-64 Bytes
    pub id: String,
    /// Contact's phone number
    pub phone_number: String,
    /// Contact's first name
    pub first_name: String,
    /// Optional . Contact's last name
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Optional . Additional data about the contact in the form of a vCard , 0-2048 bytes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vcard: Option<String>,
    /// Optional . Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional . Content of the message to be sent instead of the contact
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<InputMessageContent>,
    /// Optional . Url of the thumbnail for the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// Optional . Thumbnail width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_width: Option<i64>,
    /// Optional . Thumbnail height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_height: Option<i64>,
}

impl Default for InlineQueryResultContact {
    fn default() -> Self {
        Self {
            r#type: "contact".to_owned(),
            id: Default::default(),
            phone_number: Default::default(),
            first_name: Default::default(),
            last_name: None,
            vcard: None,
            reply_markup: None,
            input_message_content: None,
            thumbnail_url: None,
            thumbnail_width: None,
            thumbnail_height: None,
        }
    }
}

/// `InlineQueryResultDocument` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultdocument).
/// Represents a link to a file. By default, this file will be sent by the user with an optional
/// caption. Alternatively, you can use input_message_content to send a message with the specified
/// content instead of the file. Currently, only .PDF and .ZIP files can be sent using this method.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultDocument {
    /// Type of the result, must be document
    pub r#type: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// Title for the result
    pub title: String,
    /// Optional . Caption of the document to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the document caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// A valid URL for the file
    pub document_url: String,
    /// MIME type of the content of the file, either “application/pdf” or “application/zip”
    pub mime_type: String,
    /// Optional . Short description of the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional . Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional . Content of the message to be sent instead of the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<InputMessageContent>,
    /// Optional . URL of the thumbnail (JPEG only) for the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// Optional . Thumbnail width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_width: Option<i64>,
    /// Optional . Thumbnail height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_height: Option<i64>,
}

impl Default for InlineQueryResultDocument {
    fn default() -> Self {
        Self {
            r#type: "document".to_owned(),
            id: Default::default(),
            title: Default::default(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            document_url: Default::default(),
            mime_type: Default::default(),
            description: None,
            reply_markup: None,
            input_message_content: None,
            thumbnail_url: None,
            thumbnail_width: None,
            thumbnail_height: None,
        }
    }
}

/// `InlineQueryResultGame` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultgame).
/// Represents a Game .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultGame {
    /// Type of the result, must be game
    pub r#type: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// Short name of the game
    pub game_short_name: String,
    /// Optional . Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
}

impl Default for InlineQueryResultGame {
    fn default() -> Self {
        Self {
            r#type: "game".to_owned(),
            id: Default::default(),
            game_short_name: Default::default(),
            reply_markup: None,
        }
    }
}

/// `InlineQueryResultGif` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultgif).
/// Represents a link to an animated GIF file. By default, this animated GIF file will be sent by the
/// user with optional caption. Alternatively, you can use input_message_content to send a message
/// with the specified content instead of the animation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultGif {
    /// Type of the result, must be gif
    pub r#type: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid URL for the GIF file
    pub gif_url: String,
    /// Optional . Width of the GIF
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gif_width: Option<i64>,
    /// Optional . Height of the GIF
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gif_height: Option<i64>,
    /// Optional . Duration of the GIF in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gif_duration: Option<i64>,
    /// URL of the static (JPEG or GIF) or animated (MPEG4) thumbnail for the result
    pub thumbnail_url: String,
    /// Optional . MIME type of the thumbnail, must be one of “image/jpeg”, “image/gif”, or “video/mp4”.
    /// Defaults to “image/jpeg”.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_mime_type: Option<String>,
    /// Optional . Title for the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional . Caption of the GIF file to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the caption. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional . Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional . Content of the message to be sent instead of the GIF animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<InputMessageContent>,
}

impl Default for InlineQueryResultGif {
    fn default() -> Self {
        Self {
            r#type: "gif".to_owned(),
            id: Default::default(),
            gif_url: Default::default(),
            gif_width: None,
            gif_height: None,
            gif_duration: None,
            thumbnail_url: Default::default(),
            thumbnail_mime_type: None,
            title: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// `InlineQueryResultLocation` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultlocation).
/// Represents a location on a map. By default, the location will be sent by the user. Alternatively,
/// you can use input_message_content to send a message with the specified content instead of the
/// location.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultLocation {
    /// Type of the result, must be location
    pub r#type: String,
    /// Unique identifier for this result, 1-64 Bytes
    pub id: String,
    /// Location latitude in degrees
    pub latitude: f64,
    /// Location longitude in degrees
    pub longitude: f64,
    /// Location title
    pub title: String,
    /// Optional . The radius of uncertainty for the location, measured in meters; 0-1500
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_accuracy: Option<f64>,
    /// Optional . Period in seconds during which the location can be updated, must be between 60 and
    /// 86400, or 0x7FFFFFFF for live locations that can be edited indefinitely
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_period: Option<i64>,
    /// Optional . For live locations, a direction in which the user is moving, in degrees. Must be
    /// between 1 and 360 if specified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<i64>,
    /// Optional . For live locations, a maximum distance for proximity alerts about approaching another
    /// chat member, in meters. Must be between 1 and 100000 if specified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proximity_alert_radius: Option<i64>,
    /// Optional . Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional . Content of the message to be sent instead of the location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<InputMessageContent>,
    /// Optional . Url of the thumbnail for the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// Optional . Thumbnail width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_width: Option<i64>,
    /// Optional . Thumbnail height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_height: Option<i64>,
}

impl Default for InlineQueryResultLocation {
    fn default() -> Self {
        Self {
            r#type: "location".to_owned(),
            id: Default::default(),
            latitude: Default::default(),
            longitude: Default::default(),
            title: Default::default(),
            horizontal_accuracy: None,
            live_period: None,
            heading: None,
            proximity_alert_radius: None,
            reply_markup: None,
            input_message_content: None,
            thumbnail_url: None,
            thumbnail_width: None,
            thumbnail_height: None,
        }
    }
}

/// `InlineQueryResultMpeg4Gif` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif).
/// Represents a link to a video animation (H.264/MPEG-4 AVC video without sound). By default, this
/// animated MPEG-4 file will be sent by the user with optional caption. Alternatively, you can use
/// input_message_content to send a message with the specified content instead of the animation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultMpeg4Gif {
    /// Type of the result, must be mpeg4_gif
    pub r#type: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid URL for the MPEG4 file
    pub mpeg4_url: String,
    /// Optional . Video width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mpeg4_width: Option<i64>,
    /// Optional . Video height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mpeg4_height: Option<i64>,
    /// Optional . Video duration in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mpeg4_duration: Option<i64>,
    /// URL of the static (JPEG or GIF) or animated (MPEG4) thumbnail for the result
    pub thumbnail_url: String,
    /// Optional . MIME type of the thumbnail, must be one of “image/jpeg”, “image/gif”, or “video/mp4”.
    /// Defaults to “image/jpeg”.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_mime_type: Option<String>,
    /// Optional . Title for the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional . Caption of the MPEG-4 file to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the caption. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional . Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional . Content of the message to be sent instead of the video animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<InputMessageContent>,
}

impl Default for InlineQueryResultMpeg4Gif {
    fn default() -> Self {
        Self {
            r#type: "mpeg4_gif".to_owned(),
            id: Default::default(),
            mpeg4_url: Default::default(),
            mpeg4_width: None,
            mpeg4_height: None,
            mpeg4_duration: None,
            thumbnail_url: Default::default(),
            thumbnail_mime_type: None,
            title: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// `InlineQueryResultPhoto` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultphoto).
/// Represents a link to a photo. By default, this photo will be sent by the user with optional
/// caption. Alternatively, you can use input_message_content to send a message with the specified
/// content instead of the photo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultPhoto {
    /// Type of the result, must be photo
    pub r#type: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid URL of the photo. Photo must be in JPEG format. Photo size must not exceed 5MB.
    pub photo_url: String,
    /// URL of the thumbnail for the photo
    pub thumbnail_url: String,
    /// Optional . Width of the photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_width: Option<i64>,
    /// Optional . Height of the photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_height: Option<i64>,
    /// Optional . Title for the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional . Short description of the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional . Caption of the photo to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the photo caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional . Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional . Content of the message to be sent instead of the photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<InputMessageContent>,
}

impl Default for InlineQueryResultPhoto {
    fn default() -> Self {
        Self {
            r#type: "photo".to_owned(),
            id: Default::default(),
            photo_url: Default::default(),
            thumbnail_url: Default::default(),
            photo_width: None,
            photo_height: None,
            title: None,
            description: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// `InlineQueryResultVenue` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultvenue).
/// Represents a venue. By default, the venue will be sent by the user. Alternatively, you can use
/// input_message_content to send a message with the specified content instead of the venue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultVenue {
    /// Type of the result, must be venue
    pub r#type: String,
    /// Unique identifier for this result, 1-64 Bytes
    pub id: String,
    /// Latitude of the venue location in degrees
    pub latitude: f64,
    /// Longitude of the venue location in degrees
    pub longitude: f64,
    /// Title of the venue
    pub title: String,
    /// Address of the venue
    pub address: String,
    /// Optional . Foursquare identifier of the venue if known
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_id: Option<String>,
    /// Optional . Foursquare type of the venue, if known. (For example, “arts_entertainment/default”,
    /// “arts_entertainment/aquarium” or “food/icecream”.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_type: Option<String>,
    /// Optional . Google Places identifier of the venue
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_id: Option<String>,
    /// Optional . Google Places type of the venue. (See supported types .)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_type: Option<String>,
    /// Optional . Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional . Content of the message to be sent instead of the venue
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<InputMessageContent>,
    /// Optional . Url of the thumbnail for the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// Optional . Thumbnail width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_width: Option<i64>,
    /// Optional . Thumbnail height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_height: Option<i64>,
}

impl Default for InlineQueryResultVenue {
    fn default() -> Self {
        Self {
            r#type: "venue".to_owned(),
            id: Default::default(),
            latitude: Default::default(),
            longitude: Default::default(),
            title: Default::default(),
            address: Default::default(),
            foursquare_id: None,
            foursquare_type: None,
            google_place_id: None,
            google_place_type: None,
            reply_markup: None,
            input_message_content: None,
            thumbnail_url: None,
            thumbnail_width: None,
            thumbnail_height: None,
        }
    }
}

/// `InlineQueryResultVideo` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultvideo).
/// Represents a link to a page containing an embedded video player or a video file. By default, this
/// video file will be sent by the user with an optional caption. Alternatively, you can use
/// input_message_content to send a message with the specified content instead of the video.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultVideo {
    /// Type of the result, must be video
    pub r#type: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid URL for the embedded video player or video file
    pub video_url: String,
    /// MIME type of the content of the video URL, “text/html” or “video/mp4”
    pub mime_type: String,
    /// URL of the thumbnail (JPEG only) for the video
    pub thumbnail_url: String,
    /// Title for the result
    pub title: String,
    /// Optional . Caption of the video to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the video caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional . Video width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_width: Option<i64>,
    /// Optional . Video height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_height: Option<i64>,
    /// Optional . Video duration in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_duration: Option<i64>,
    /// Optional . Short description of the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional . Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional . Content of the message to be sent instead of the video. This field is required if
    /// InlineQueryResultVideo is used to send an HTML-page as a result (e.g., a YouTube video).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<InputMessageContent>,
}

impl Default for InlineQueryResultVideo {
    fn default() -> Self {
        Self {
            r#type: "video".to_owned(),
            id: Default::default(),
            video_url: Default::default(),
            mime_type: Default::default(),
            thumbnail_url: Default::default(),
            title: Default::default(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            video_width: None,
            video_height: None,
            video_duration: None,
            description: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// `InlineQueryResultVoice` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultvoice).
/// Represents a link to a voice recording in an .OGG container encoded with OPUS. By default, this
/// voice recording will be sent by the user. Alternatively, you can use input_message_content to send
/// a message with the specified content instead of the the voice message.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultVoice {
    /// Type of the result, must be voice
    pub r#type: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid URL for the voice recording
    pub voice_url: String,
    /// Recording title
    pub title: String,
    /// Optional . Caption, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the voice message caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . Recording duration in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_duration: Option<i64>,
    /// Optional . Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional . Content of the message to be sent instead of the voice recording
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<InputMessageContent>,
}

impl Default for InlineQueryResultVoice {
    fn default() -> Self {
        Self {
            r#type: "voice".to_owned(),
            id: Default::default(),
            voice_url: Default::default(),
            title: Default::default(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            voice_duration: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// `InlineQueryResultsButton` — see the [official definition](https://core.telegram.org/bots/api#inlinequeryresultsbutton).
/// This object represents a button to be shown above inline query results. You must use exactly one
/// of the optional fields.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultsButton {
    /// Label text on the button
    pub text: String,
    /// Optional . Description of the Web App that will be launched when the user presses the button. The
    /// Web App will be able to switch back to the inline mode using the method switchInlineQuery inside
    /// the Web App.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_app: Option<WebAppInfo>,
    /// Optional . Deep-linking parameter for the /start message sent to the bot when a user presses the
    /// button. 1-64 characters, only A-Z , a-z , 0-9 , _ and - are allowed. Example: An inline bot that
    /// sends YouTube videos can ask the user to connect the bot to their YouTube account to adapt search
    /// results accordingly. To do this, it displays a 'Connect your YouTube account' button above the
    /// results, or even before showing any. The user presses the button, switches to a private chat with
    /// the bot and, in doing so, passes a start parameter that instructs the bot to return an OAuth link.
    /// Once done, the bot can offer a switch_inline button so that the user can easily return to the chat
    /// where they wanted to use the bot's inline capabilities.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_parameter: Option<String>,
}

/// `InputChecklist` — see the [official definition](https://core.telegram.org/bots/api#inputchecklist).
/// Describes a checklist to create.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InputChecklist {
    /// Title of the checklist; 1-255 characters after entities parsing
    pub title: String,
    /// Optional . Mode for parsing entities in the title. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the title, which can be specified instead of
    /// parse_mode. Currently, only bold , italic , underline , strikethrough , spoiler , custom_emoji ,
    /// and date_time entities are allowed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_entities: Option<Vec<MessageEntity>>,
    /// List of 1-30 tasks in the checklist
    pub tasks: Vec<InputChecklistTask>,
    /// Optional . Pass True if other users can add tasks to the checklist
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub others_can_add_tasks: Option<bool>,
    /// Optional . Pass True if other users can mark tasks as done or not done in the checklist
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub others_can_mark_tasks_as_done: Option<bool>,
}

/// `InputChecklistTask` — see the [official definition](https://core.telegram.org/bots/api#inputchecklisttask).
/// Describes a task to add to a checklist.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InputChecklistTask {
    /// Unique identifier of the task; must be positive and unique among all task identifiers currently
    /// present in the checklist
    pub id: i64,
    /// Text of the task; 1-100 characters after entities parsing
    pub text: String,
    /// Optional . Mode for parsing entities in the text. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the text, which can be specified instead of
    /// parse_mode. Currently, only bold , italic , underline , strikethrough , spoiler , custom_emoji ,
    /// and date_time entities are allowed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_entities: Option<Vec<MessageEntity>>,
}

/// `InputContactMessageContent` — see the [official definition](https://core.telegram.org/bots/api#inputcontactmessagecontent).
/// Represents the content of a contact message to be sent as the result of an inline query.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InputContactMessageContent {
    /// Contact's phone number
    pub phone_number: String,
    /// Contact's first name
    pub first_name: String,
    /// Optional . Contact's last name
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Optional . Additional data about the contact in the form of a vCard , 0-2048 bytes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vcard: Option<String>,
}

/// `InputInvoiceMessageContent` — see the [official definition](https://core.telegram.org/bots/api#inputinvoicemessagecontent).
/// Represents the content of an invoice message to be sent as the result of an inline query.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InputInvoiceMessageContent {
    /// Product name, 1-32 characters
    pub title: String,
    /// Product description, 1-255 characters
    pub description: String,
    /// Bot-defined invoice payload, 1-128 bytes. This will not be displayed to the user, use it for your
    /// internal processes.
    pub payload: String,
    /// Optional . Payment provider token, obtained via @BotFather . Pass an empty string for payments in
    /// Telegram Stars .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_token: Option<String>,
    /// Three-letter ISO 4217 currency code, see more on currencies . Pass “XTR” for payments in Telegram
    /// Stars .
    pub currency: String,
    /// Price breakdown, a JSON-serialized list of components (e.g. product price, tax, discount, delivery
    /// cost, delivery tax, bonus, etc.). Must contain exactly one item for payments in Telegram Stars .
    pub prices: Vec<LabeledPrice>,
    /// Optional . The maximum accepted amount for tips in the smallest units of the currency (integer,
    /// not float/double). For example, for a maximum tip of US$ 1.45 pass max_tip_amount = 145 . See the
    /// exp parameter in currencies.json , it shows the number of digits past the decimal point for each
    /// currency (2 for the majority of currencies). Defaults to 0. Not supported for payments in Telegram
    /// Stars .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tip_amount: Option<i64>,
    /// Optional . A JSON-serialized Array of suggested amounts of tip in the smallest units of the
    /// currency (integer, not float/double). At most 4 suggested tip amounts can be specified. The
    /// suggested tip amounts must be positive, passed in a strictly increased order and must not exceed
    /// max_tip_amount .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_tip_amounts: Option<Vec<i64>>,
    /// Optional . A JSON-serialized object for data about the invoice, which will be shared with the
    /// payment provider. A detailed description of the required fields should be provided by the payment
    /// provider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_data: Option<String>,
    /// Optional . URL of the product photo for the invoice. Can be a photo of the goods or a marketing
    /// image for a service.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_url: Option<String>,
    /// Optional . Photo size in bytes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_size: Option<i64>,
    /// Optional . Photo width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_width: Option<i64>,
    /// Optional . Photo height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_height: Option<i64>,
    /// Optional . Pass True if you require the user's full name to complete the order. Ignored for
    /// payments in Telegram Stars .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub need_name: Option<bool>,
    /// Optional . Pass True if you require the user's phone number to complete the order. Ignored for
    /// payments in Telegram Stars .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub need_phone_number: Option<bool>,
    /// Optional . Pass True if you require the user's email address to complete the order. Ignored for
    /// payments in Telegram Stars .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub need_email: Option<bool>,
    /// Optional . Pass True if you require the user's shipping address to complete the order. Ignored for
    /// payments in Telegram Stars .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub need_shipping_address: Option<bool>,
    /// Optional . Pass True if the user's phone number should be sent to the provider. Ignored for
    /// payments in Telegram Stars .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_phone_number_to_provider: Option<bool>,
    /// Optional . Pass True if the user's email address should be sent to the provider. Ignored for
    /// payments in Telegram Stars .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_email_to_provider: Option<bool>,
    /// Optional . Pass True if the final price depends on the shipping method. Ignored for payments in
    /// Telegram Stars .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_flexible: Option<bool>,
}

/// `InputLocationMessageContent` — see the [official definition](https://core.telegram.org/bots/api#inputlocationmessagecontent).
/// Represents the content of a location message to be sent as the result of an inline query.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InputLocationMessageContent {
    /// Latitude of the location in degrees
    pub latitude: f64,
    /// Longitude of the location in degrees
    pub longitude: f64,
    /// Optional . The radius of uncertainty for the location, measured in meters; 0-1500
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_accuracy: Option<f64>,
    /// Optional . Period in seconds during which the location can be updated, must be between 60 and
    /// 86400, or 0x7FFFFFFF for live locations that can be edited indefinitely
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_period: Option<i64>,
    /// Optional . For live locations, a direction in which the user is moving, in degrees. Must be
    /// between 1 and 360 if specified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<i64>,
    /// Optional . For live locations, a maximum distance for proximity alerts about approaching another
    /// chat member, in meters. Must be between 1 and 100000 if specified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proximity_alert_radius: Option<i64>,
}

/// `InputMediaAnimation` — see the [official definition](https://core.telegram.org/bots/api#inputmediaanimation).
/// Represents an animation file (GIF or H.264/MPEG-4 AVC video without sound) to be sent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaAnimation {
    /// Type of the media, must be animation
    pub r#type: String,
    /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended),
    /// pass an HTTP URL for Telegram to get a file from the Internet, or pass
    /// “attach://<file_attach_name>” to upload a new one using multipart/form-data under
    /// <file_attach_name> name. More information on Sending Files »
    pub media: crate::input_file::InputFile,
    /// Optional . Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
    /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
    /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
    /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
    /// pass “attach://<file_attach_name>” if the thumbnail was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files »
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::input_file::InputFile>,
    /// Optional . Caption of the animation to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the animation caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional . Animation width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// Optional . Animation height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// Optional . Animation duration in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// Optional . Pass True if the animation needs to be covered with a spoiler animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
}

impl Default for InputMediaAnimation {
    fn default() -> Self {
        Self {
            r#type: "animation".to_owned(),
            media: Default::default(),
            thumbnail: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            width: None,
            height: None,
            duration: None,
            has_spoiler: None,
        }
    }
}

/// `InputMediaAudio` — see the [official definition](https://core.telegram.org/bots/api#inputmediaaudio).
/// Represents an audio file to be treated as music to be sent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaAudio {
    /// Type of the media, must be audio
    pub r#type: String,
    /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended),
    /// pass an HTTP URL for Telegram to get a file from the Internet, or pass
    /// “attach://<file_attach_name>” to upload a new one using multipart/form-data under
    /// <file_attach_name> name. More information on Sending Files »
    pub media: crate::input_file::InputFile,
    /// Optional . Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
    /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
    /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
    /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
    /// pass “attach://<file_attach_name>” if the thumbnail was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files »
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::input_file::InputFile>,
    /// Optional . Caption of the audio to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the audio caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . Duration of the audio in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// Optional . Performer of the audio
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performer: Option<String>,
    /// Optional . Title of the audio
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

impl Default for InputMediaAudio {
    fn default() -> Self {
        Self {
            r#type: "audio".to_owned(),
            media: Default::default(),
            thumbnail: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            duration: None,
            performer: None,
            title: None,
        }
    }
}

/// `InputMediaDocument` — see the [official definition](https://core.telegram.org/bots/api#inputmediadocument).
/// Represents a general file to be sent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaDocument {
    /// Type of the media, must be document
    pub r#type: String,
    /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended),
    /// pass an HTTP URL for Telegram to get a file from the Internet, or pass
    /// “attach://<file_attach_name>” to upload a new one using multipart/form-data under
    /// <file_attach_name> name. More information on Sending Files »
    pub media: crate::input_file::InputFile,
    /// Optional . Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
    /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
    /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
    /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
    /// pass “attach://<file_attach_name>” if the thumbnail was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files »
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::input_file::InputFile>,
    /// Optional . Caption of the document to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the document caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . Disables automatic server-side content type detection for files uploaded using
    /// multipart/form-data. Always True , if the document is sent as part of an album.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disable_content_type_detection: Option<bool>,
}

impl Default for InputMediaDocument {
    fn default() -> Self {
        Self {
            r#type: "document".to_owned(),
            media: Default::default(),
            thumbnail: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            disable_content_type_detection: None,
        }
    }
}

/// `InputMediaLink` — see the [official definition](https://core.telegram.org/bots/api#inputmedialink).
/// Represents an HTTP link to be sent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaLink {
    /// Type of the media, must be link
    pub r#type: String,
    /// HTTP URL of the link
    pub url: String,
}

impl Default for InputMediaLink {
    fn default() -> Self {
        Self {
            r#type: "link".to_owned(),
            url: Default::default(),
        }
    }
}

/// `InputMediaLivePhoto` — see the [official definition](https://core.telegram.org/bots/api#inputmedialivephoto).
/// Represents a live photo to be sent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaLivePhoto {
    /// Type of the media, must be live_photo
    pub r#type: String,
    /// Video of the live photo to send. Pass a file_id to send a file that exists on the Telegram servers
    /// (recommended) or pass “attach://<file_attach_name>” to upload a new one using multipart/form-data
    /// under <file_attach_name> name. More information on Sending Files » . Sending live photos by a URL
    /// is currently unsupported.
    pub media: crate::input_file::InputFile,
    /// The static photo to send. Pass a file_id to send a file that exists on the Telegram servers
    /// (recommended) or pass “attach://<file_attach_name>” to upload a new one using multipart/form-data
    /// under <file_attach_name> name. More information on Sending Files » . Sending live photos by a URL
    /// is currently unsupported.
    pub photo: crate::input_file::InputFile,
    /// Optional . Caption of the live photo to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the live photo caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional . Pass True if the live photo needs to be covered with a spoiler animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
}

impl Default for InputMediaLivePhoto {
    fn default() -> Self {
        Self {
            r#type: "live_photo".to_owned(),
            media: Default::default(),
            photo: Default::default(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            has_spoiler: None,
        }
    }
}

/// `InputMediaLocation` — see the [official definition](https://core.telegram.org/bots/api#inputmedialocation).
/// Represents a location to be sent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaLocation {
    /// Type of the media, must be location
    pub r#type: String,
    /// Latitude of the location
    pub latitude: f64,
    /// Longitude of the location
    pub longitude: f64,
    /// Optional . The radius of uncertainty for the location, measured in meters; 0-1500
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_accuracy: Option<f64>,
}

impl Default for InputMediaLocation {
    fn default() -> Self {
        Self {
            r#type: "location".to_owned(),
            latitude: Default::default(),
            longitude: Default::default(),
            horizontal_accuracy: None,
        }
    }
}

/// `InputMediaPhoto` — see the [official definition](https://core.telegram.org/bots/api#inputmediaphoto).
/// Represents a photo to be sent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaPhoto {
    /// Type of the media, must be photo
    pub r#type: String,
    /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended),
    /// pass an HTTP URL for Telegram to get a file from the Internet, or pass
    /// “attach://<file_attach_name>” to upload a new one using multipart/form-data under
    /// <file_attach_name> name. More information on Sending Files »
    pub media: crate::input_file::InputFile,
    /// Optional . Caption of the photo to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the photo caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional . Pass True if the photo needs to be covered with a spoiler animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
}

impl Default for InputMediaPhoto {
    fn default() -> Self {
        Self {
            r#type: "photo".to_owned(),
            media: Default::default(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            has_spoiler: None,
        }
    }
}

/// `InputMediaSticker` — see the [official definition](https://core.telegram.org/bots/api#inputmediasticker).
/// Represents a sticker file to be sent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaSticker {
    /// Type of the media, must be sticker
    pub r#type: String,
    /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended),
    /// pass an HTTP URL for Telegram to get a .WEBP sticker from the Internet, or pass
    /// “attach://<file_attach_name>” to upload a new .WEBP, .TGS, or .WEBM sticker using
    /// multipart/form-data under <file_attach_name> name. More information on Sending Files »
    pub media: crate::input_file::InputFile,
    /// Optional . Emoji associated with the sticker; only for just uploaded stickers
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emoji: Option<String>,
}

impl Default for InputMediaSticker {
    fn default() -> Self {
        Self {
            r#type: "sticker".to_owned(),
            media: Default::default(),
            emoji: None,
        }
    }
}

/// `InputMediaVenue` — see the [official definition](https://core.telegram.org/bots/api#inputmediavenue).
/// Represents a venue to be sent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaVenue {
    /// Type of the media, must be venue
    pub r#type: String,
    /// Latitude of the location
    pub latitude: f64,
    /// Longitude of the location
    pub longitude: f64,
    /// Name of the venue
    pub title: String,
    /// Address of the venue
    pub address: String,
    /// Optional . Foursquare identifier of the venue
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_id: Option<String>,
    /// Optional . Foursquare type of the venue, if known. (For example, “arts_entertainment/default”,
    /// “arts_entertainment/aquarium” or “food/icecream”.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_type: Option<String>,
    /// Optional . Google Places identifier of the venue
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_id: Option<String>,
    /// Optional . Google Places type of the venue. (See supported types .)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_type: Option<String>,
}

impl Default for InputMediaVenue {
    fn default() -> Self {
        Self {
            r#type: "venue".to_owned(),
            latitude: Default::default(),
            longitude: Default::default(),
            title: Default::default(),
            address: Default::default(),
            foursquare_id: None,
            foursquare_type: None,
            google_place_id: None,
            google_place_type: None,
        }
    }
}

/// `InputMediaVideo` — see the [official definition](https://core.telegram.org/bots/api#inputmediavideo).
/// Represents a video to be sent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaVideo {
    /// Type of the media, must be video
    pub r#type: String,
    /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended),
    /// pass an HTTP URL for Telegram to get a file from the Internet, or pass
    /// “attach://<file_attach_name>” to upload a new one using multipart/form-data under
    /// <file_attach_name> name. More information on Sending Files »
    pub media: crate::input_file::InputFile,
    /// Optional . Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
    /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
    /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
    /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
    /// pass “attach://<file_attach_name>” if the thumbnail was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files »
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::input_file::InputFile>,
    /// Optional . Cover for the video in the message. Pass a file_id to send a file that exists on the
    /// Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or
    /// pass “attach://<file_attach_name>” to upload a new one using multipart/form-data under
    /// <file_attach_name> name. More information on Sending Files »
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<crate::input_file::InputFile>,
    /// Optional . Start timestamp for the video in the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_timestamp: Option<i64>,
    /// Optional . Caption of the video to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the video caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional . Video width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// Optional . Video height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// Optional . Video duration in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// Optional . Pass True if the uploaded video is suitable for streaming
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supports_streaming: Option<bool>,
    /// Optional . Pass True if the video needs to be covered with a spoiler animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
}

impl Default for InputMediaVideo {
    fn default() -> Self {
        Self {
            r#type: "video".to_owned(),
            media: Default::default(),
            thumbnail: None,
            cover: None,
            start_timestamp: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            width: None,
            height: None,
            duration: None,
            supports_streaming: None,
            has_spoiler: None,
        }
    }
}

/// `InputMediaVoiceNote` — see the [official definition](https://core.telegram.org/bots/api#inputmediavoicenote).
/// Represents a voice message file to be sent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaVoiceNote {
    /// Type of the media, must be voice_note
    pub r#type: String,
    /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended),
    /// pass an HTTP URL for Telegram to get a file from the Internet, or pass
    /// "attach://<file_attach_name>" to upload a new one using multipart/form-data under
    /// <file_attach_name> name. More information on Sending Files »
    pub media: crate::input_file::InputFile,
    /// Optional . Caption of the voice message to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . Mode for parsing entities in the voice message caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . Duration of the voice message in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
}

impl Default for InputMediaVoiceNote {
    fn default() -> Self {
        Self {
            r#type: "voice_note".to_owned(),
            media: Default::default(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            duration: None,
        }
    }
}

/// `InputPaidMediaLivePhoto` — see the [official definition](https://core.telegram.org/bots/api#inputpaidmedialivephoto).
/// The paid media to send is a live photo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputPaidMediaLivePhoto {
    /// Type of the media, must be live_photo
    pub r#type: String,
    /// Video of the live photo to send. Pass a file_id to send a file that exists on the Telegram servers
    /// (recommended) or pass “attach://<file_attach_name>” to upload a new one using multipart/form-data
    /// under <file_attach_name> name. More information on Sending Files » . Sending live photos by a URL
    /// is currently unsupported.
    pub media: crate::input_file::InputFile,
    /// The static photo to send. Pass a file_id to send a file that exists on the Telegram servers
    /// (recommended) or pass “attach://<file_attach_name>” to upload a new one using multipart/form-data
    /// under <file_attach_name> name. More information on Sending Files » . Sending live photos by a URL
    /// is currently unsupported.
    pub photo: crate::input_file::InputFile,
}

impl Default for InputPaidMediaLivePhoto {
    fn default() -> Self {
        Self {
            r#type: "live_photo".to_owned(),
            media: Default::default(),
            photo: Default::default(),
        }
    }
}

/// `InputPaidMediaPhoto` — see the [official definition](https://core.telegram.org/bots/api#inputpaidmediaphoto).
/// The paid media to send is a photo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputPaidMediaPhoto {
    /// Type of the media, must be photo
    pub r#type: String,
    /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended),
    /// pass an HTTP URL for Telegram to get a file from the Internet, or pass
    /// “attach://<file_attach_name>” to upload a new one using multipart/form-data under
    /// <file_attach_name> name. More information on Sending Files »
    pub media: crate::input_file::InputFile,
}

impl Default for InputPaidMediaPhoto {
    fn default() -> Self {
        Self {
            r#type: "photo".to_owned(),
            media: Default::default(),
        }
    }
}

/// `InputPaidMediaVideo` — see the [official definition](https://core.telegram.org/bots/api#inputpaidmediavideo).
/// The paid media to send is a video.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputPaidMediaVideo {
    /// Type of the media, must be video
    pub r#type: String,
    /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended),
    /// pass an HTTP URL for Telegram to get a file from the Internet, or pass
    /// “attach://<file_attach_name>” to upload a new one using multipart/form-data under
    /// <file_attach_name> name. More information on Sending Files »
    pub media: crate::input_file::InputFile,
    /// Optional . Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
    /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
    /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
    /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
    /// pass “attach://<file_attach_name>” if the thumbnail was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files »
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::input_file::InputFile>,
    /// Optional . Cover for the video in the message. Pass a file_id to send a file that exists on the
    /// Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or
    /// pass “attach://<file_attach_name>” to upload a new one using multipart/form-data under
    /// <file_attach_name> name. More information on Sending Files »
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<crate::input_file::InputFile>,
    /// Optional . Start timestamp for the video in the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_timestamp: Option<i64>,
    /// Optional . Video width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// Optional . Video height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// Optional . Video duration in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// Optional . Pass True if the uploaded video is suitable for streaming
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supports_streaming: Option<bool>,
}

impl Default for InputPaidMediaVideo {
    fn default() -> Self {
        Self {
            r#type: "video".to_owned(),
            media: Default::default(),
            thumbnail: None,
            cover: None,
            start_timestamp: None,
            width: None,
            height: None,
            duration: None,
            supports_streaming: None,
        }
    }
}

/// `InputPollOption` — see the [official definition](https://core.telegram.org/bots/api#inputpolloption).
/// This object contains information about one answer option in a poll to be sent.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InputPollOption {
    /// Option text, 1-100 characters
    pub text: String,
    /// Optional . Mode for parsing entities in the text. See formatting options for more details.
    /// Currently, only custom emoji entities are allowed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_parse_mode: Option<String>,
    /// Optional . A JSON-serialized list of special entities that appear in the poll option text. It can
    /// be specified instead of text_parse_mode .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_entities: Option<Vec<MessageEntity>>,
    /// Optional . Media added to the poll option
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<InputPollOptionMedia>,
}

/// `InputProfilePhotoAnimated` — see the [official definition](https://core.telegram.org/bots/api#inputprofilephotoanimated).
/// An animated profile photo in the MPEG4 format.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputProfilePhotoAnimated {
    /// Type of the profile photo, must be animated
    pub r#type: String,
    /// The animated profile photo. Profile photos can't be reused and can only be uploaded as a new file,
    /// so you can pass “attach://<file_attach_name>” if the photo was uploaded using multipart/form-data
    /// under <file_attach_name>. More information on Sending Files »
    pub animation: crate::input_file::InputFile,
    /// Optional . Timestamp in seconds of the frame that will be used as the static profile photo.
    /// Defaults to 0.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub main_frame_timestamp: Option<f64>,
}

impl Default for InputProfilePhotoAnimated {
    fn default() -> Self {
        Self {
            r#type: "animated".to_owned(),
            animation: Default::default(),
            main_frame_timestamp: None,
        }
    }
}

/// `InputProfilePhotoStatic` — see the [official definition](https://core.telegram.org/bots/api#inputprofilephotostatic).
/// A static profile photo in the .JPG format.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputProfilePhotoStatic {
    /// Type of the profile photo, must be static
    pub r#type: String,
    /// The static profile photo. Profile photos can't be reused and can only be uploaded as a new file,
    /// so you can pass “attach://<file_attach_name>” if the photo was uploaded using multipart/form-data
    /// under <file_attach_name>. More information on Sending Files »
    pub photo: crate::input_file::InputFile,
}

impl Default for InputProfilePhotoStatic {
    fn default() -> Self {
        Self {
            r#type: "static".to_owned(),
            photo: Default::default(),
        }
    }
}

/// `InputRichBlockAnchor` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockanchor).
/// A block with an anchor, corresponding to the HTML tag <a> with the attribute name .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockAnchor {
    /// Type of the block, always “anchor”
    pub r#type: String,
    /// The name of the anchor
    pub name: String,
}

impl Default for InputRichBlockAnchor {
    fn default() -> Self {
        Self {
            r#type: "anchor".to_owned(),
            name: Default::default(),
        }
    }
}

/// `InputRichBlockAnimation` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockanimation).
/// A block with an animation, corresponding to the HTML tag <video> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockAnimation {
    /// Type of the block, always “animation”
    pub r#type: String,
    /// The animation. Caption is ignored.
    pub animation: InputMediaAnimation,
    /// Optional . Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl Default for InputRichBlockAnimation {
    fn default() -> Self {
        Self {
            r#type: "animation".to_owned(),
            animation: Default::default(),
            caption: None,
        }
    }
}

/// `InputRichBlockAudio` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockaudio).
/// A block with a music file, corresponding to the HTML tag <audio> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockAudio {
    /// Type of the block, always “audio”
    pub r#type: String,
    /// The audio. Caption is ignored.
    pub audio: InputMediaAudio,
    /// Optional . Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl Default for InputRichBlockAudio {
    fn default() -> Self {
        Self {
            r#type: "audio".to_owned(),
            audio: Default::default(),
            caption: None,
        }
    }
}

/// `InputRichBlockBlockQuotation` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockblockquotation).
/// A block quotation, corresponding to the HTML tag <blockquote> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockBlockQuotation {
    /// Type of the block, always “blockquote”
    pub r#type: String,
    /// Content of the block
    pub blocks: Vec<InputRichBlock>,
    /// Optional . Credit of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

impl Default for InputRichBlockBlockQuotation {
    fn default() -> Self {
        Self {
            r#type: "blockquote".to_owned(),
            blocks: Default::default(),
            credit: None,
        }
    }
}

/// `InputRichBlockButtons` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockbuttons).
/// A block containing a list of buttons that are shown in one row, corresponding to the custom HTML
/// tag <tg-button-row> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockButtons {
    /// Type of the block, always “buttons”
    pub r#type: String,
    /// List of 1-8 buttons to send
    pub buttons: Vec<RichMessageButton>,
    /// Optional . Horizontal alignment of the buttons. Currently, must be one of “left”, “center”, or
    /// “right”.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<String>,
}

impl Default for InputRichBlockButtons {
    fn default() -> Self {
        Self {
            r#type: "buttons".to_owned(),
            buttons: Default::default(),
            align: None,
        }
    }
}

/// `InputRichBlockCollage` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockcollage).
/// A collage, corresponding to the custom HTML tag <tg-collage> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockCollage {
    /// Type of the block, always “collage”
    pub r#type: String,
    /// Elements of the collage
    pub blocks: Vec<InputRichBlock>,
    /// Optional . Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl Default for InputRichBlockCollage {
    fn default() -> Self {
        Self {
            r#type: "collage".to_owned(),
            blocks: Default::default(),
            caption: None,
        }
    }
}

/// `InputRichBlockDetails` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockdetails).
/// An expandable block for details disclosure, corresponding to the HTML tag <details> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockDetails {
    /// Type of the block, always “details”
    pub r#type: String,
    /// Always shown summary of the block
    pub summary: RichText,
    /// Content of the block
    pub blocks: Vec<InputRichBlock>,
    /// Optional . Pass True if the content of the block is visible by default
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_open: Option<bool>,
}

/// `InputRichBlockDivider` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockdivider).
/// A divider, corresponding to the HTML tag <hr/> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockDivider {
    /// Type of the block, always “divider”
    pub r#type: String,
}

impl Default for InputRichBlockDivider {
    fn default() -> Self {
        Self {
            r#type: "divider".to_owned(),
        }
    }
}

/// `InputRichBlockDocument` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockdocument).
/// A block with a general file, corresponding to the custom HTML tag <tg-document> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockDocument {
    /// Type of the block, always “document”
    pub r#type: String,
    /// The document. Caption is ignored.
    pub document: InputMediaDocument,
    /// Optional . Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl Default for InputRichBlockDocument {
    fn default() -> Self {
        Self {
            r#type: "document".to_owned(),
            document: Default::default(),
            caption: None,
        }
    }
}

/// `InputRichBlockExpandableBlockQuotation` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation).
/// A block quotation, corresponding to the HTML tag <blockquote> with custom attribute "expandable" .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockExpandableBlockQuotation {
    /// Type of the block, always “expandable_blockquote”
    pub r#type: String,
    /// Content of the block
    pub text: RichText,
    /// Optional . Credit of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

/// `InputRichBlockFooter` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockfooter).
/// A footer, corresponding to the HTML tag <footer> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockFooter {
    /// Type of the block, always “footer”
    pub r#type: String,
    /// Text of the block
    pub text: RichText,
}

/// `InputRichBlockList` — see the [official definition](https://core.telegram.org/bots/api#inputrichblocklist).
/// A list of blocks, corresponding to the HTML tag <ul> or <ol> with multiple nested tags <li> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockList {
    /// Type of the block, always “list”
    pub r#type: String,
    /// Items of the list
    pub items: Vec<InputRichBlockListItem>,
}

impl Default for InputRichBlockList {
    fn default() -> Self {
        Self {
            r#type: "list".to_owned(),
            items: Default::default(),
        }
    }
}

/// `InputRichBlockListItem` — see the [official definition](https://core.telegram.org/bots/api#inputrichblocklistitem).
/// An item of a list to be sent.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockListItem {
    /// The content of the item
    pub blocks: Vec<InputRichBlock>,
    /// Optional . Pass True if the item has a checkbox
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_checkbox: Option<bool>,
    /// Optional . Pass True if the item has a checked checkbox
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_checked: Option<bool>,
    /// Optional . For ordered lists, the numeric value of the item label
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<i64>,
    /// Optional . For ordered lists, the type of the item label; must be one of “a” for lowercase
    /// letters, “A” for uppercase letters, “i” for lowercase Roman numerals, “I” for uppercase Roman
    /// numerals, or “1” for decimal numbers
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}

/// `InputRichBlockMap` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockmap).
/// A block with a map, corresponding to the custom HTML tag <tg-map> . The map's width and height
/// must not exceed 10000 in total. The width and height ratio must be at most 20.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockMap {
    /// Type of the block, always “map”
    pub r#type: String,
    /// Location of the center of the map
    pub location: Location,
    /// Optional . Map zoom level; 0-24
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zoom: Option<i64>,
    /// Optional . Map width; 0-10000
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// Optional . Map height; 0-10000
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// Optional . Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl Default for InputRichBlockMap {
    fn default() -> Self {
        Self {
            r#type: "map".to_owned(),
            location: Default::default(),
            zoom: None,
            width: None,
            height: None,
            caption: None,
        }
    }
}

/// `InputRichBlockMathematicalExpression` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockmathematicalexpression).
/// A block with a mathematical expression in LaTeX format, corresponding to the custom HTML tag
/// <tg-math-block> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockMathematicalExpression {
    /// Type of the block, always “mathematical_expression”
    pub r#type: String,
    /// The mathematical expression in LaTeX format
    pub expression: String,
}

impl Default for InputRichBlockMathematicalExpression {
    fn default() -> Self {
        Self {
            r#type: "mathematical_expression".to_owned(),
            expression: Default::default(),
        }
    }
}

/// `InputRichBlockParagraph` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockparagraph).
/// A text paragraph, corresponding to the HTML tag <p> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockParagraph {
    /// Type of the block, always “paragraph”
    pub r#type: String,
    /// Text of the block
    pub text: RichText,
}

/// `InputRichBlockPhoto` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockphoto).
/// A block with a photo, corresponding to the HTML tag <img> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockPhoto {
    /// Type of the block, always “photo”
    pub r#type: String,
    /// The photo. Caption is ignored.
    pub photo: InputMediaPhoto,
    /// Optional . Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl Default for InputRichBlockPhoto {
    fn default() -> Self {
        Self {
            r#type: "photo".to_owned(),
            photo: Default::default(),
            caption: None,
        }
    }
}

/// `InputRichBlockPreformatted` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockpreformatted).
/// A preformatted text block, corresponding to the nested HTML tags <pre> and <code> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockPreformatted {
    /// Type of the block, always “pre”
    pub r#type: String,
    /// Text of the block
    pub text: RichText,
    /// Optional . The programming language of the text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

/// `InputRichBlockPullQuotation` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockpullquotation).
/// A quotation with centered text, loosely corresponding to the HTML tag <aside> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockPullQuotation {
    /// Type of the block, always “pullquote”
    pub r#type: String,
    /// Text of the block
    pub text: RichText,
    /// Optional . Credit of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

/// `InputRichBlockSectionHeading` — see the [official definition](https://core.telegram.org/bots/api#inputrichblocksectionheading).
/// A section heading, corresponding to the HTML tags <h1> , <h2> , <h3> , <h4> , <h5> , or <h6> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockSectionHeading {
    /// Type of the block, always “heading”
    pub r#type: String,
    /// Text of the block
    pub text: RichText,
    /// Relative size of the text font; 1-6, 1 is the largest, 6 is the smallest
    pub size: i64,
}

/// `InputRichBlockSlideshow` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockslideshow).
/// A slideshow, corresponding to the custom HTML tag <tg-slideshow> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockSlideshow {
    /// Type of the block, always “slideshow”
    pub r#type: String,
    /// Elements of the slideshow
    pub blocks: Vec<InputRichBlock>,
    /// Optional . Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl Default for InputRichBlockSlideshow {
    fn default() -> Self {
        Self {
            r#type: "slideshow".to_owned(),
            blocks: Default::default(),
            caption: None,
        }
    }
}

/// `InputRichBlockTable` — see the [official definition](https://core.telegram.org/bots/api#inputrichblocktable).
/// A table, corresponding to the HTML tag <table> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockTable {
    /// Type of the block, always “table”
    pub r#type: String,
    /// Cells of the table
    pub cells: Vec<Vec<RichBlockTableCell>>,
    /// Optional . Pass True if the table has borders
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_bordered: Option<bool>,
    /// Optional . Pass True if the table is striped
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_striped: Option<bool>,
    /// Optional . Pass True if table cells must have smaller indents
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_compact: Option<bool>,
    /// Optional . Caption of the table
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichText>,
}

impl Default for InputRichBlockTable {
    fn default() -> Self {
        Self {
            r#type: "table".to_owned(),
            cells: Default::default(),
            is_bordered: None,
            is_striped: None,
            is_compact: None,
            caption: None,
        }
    }
}

/// `InputRichBlockThinking` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockthinking).
/// A block with a “Thinking…” placeholder, corresponding to the custom HTML tag <tg-thinking> . The
/// block may be used only in sendRichMessageDraft , therefore it can't be received in messages. See
/// https://t.me/addemoji/AIActions for examples of custom emoji that are recommended for usage in the
/// block.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockThinking {
    /// Type of the block, always “thinking”
    pub r#type: String,
    /// Text of the block. See https://t.me/addemoji/AIActions for examples of custom emoji that are
    /// recommended for usage in the block.
    pub text: RichText,
}

/// `InputRichBlockVideo` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockvideo).
/// A block with a video, corresponding to the HTML tag <video> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockVideo {
    /// Type of the block, always “video”
    pub r#type: String,
    /// The video. Caption is ignored.
    pub video: InputMediaVideo,
    /// Optional . Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl Default for InputRichBlockVideo {
    fn default() -> Self {
        Self {
            r#type: "video".to_owned(),
            video: Default::default(),
            caption: None,
        }
    }
}

/// `InputRichBlockVoiceNote` — see the [official definition](https://core.telegram.org/bots/api#inputrichblockvoicenote).
/// A block with a voice note, corresponding to the HTML tag <audio> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockVoiceNote {
    /// Type of the block, always “voice_note”
    pub r#type: String,
    /// The voice note. Caption is ignored.
    pub voice_note: InputMediaVoiceNote,
    /// Optional . Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl Default for InputRichBlockVoiceNote {
    fn default() -> Self {
        Self {
            r#type: "voice_note".to_owned(),
            voice_note: Default::default(),
            caption: None,
        }
    }
}

/// `InputRichMessage` — see the [official definition](https://core.telegram.org/bots/api#inputrichmessage).
/// Describes a rich message to be sent. Exactly one of the fields html , markdown , or blocks must be
/// used.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InputRichMessage {
    /// Optional . Content of the rich message to send described as a list of blocks
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocks: Option<Vec<InputRichBlock>>,
    /// Optional . Content of the rich message to send described using HTML formatting. See rich message
    /// formatting options for more details. Use media field to specify the media used in the message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// Optional . Content of the rich message to send described using Markdown formatting. See rich
    /// message formatting options for more details. Use media field to specify the media used in the
    /// message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub markdown: Option<String>,
    /// Optional . List of media that are specified in the markdown or html fields using tg://photo?id= ,
    /// tg://video?id= , tg://document?id= , and tg://audio?id= links
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<Vec<InputRichMessageMedia>>,
    /// Optional . Pass True if the rich message must be shown right-to-left
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_rtl: Option<bool>,
    /// Optional . Pass True to skip automatic detection of entities (e.g., URLs, email addresses,
    /// username mentions, hashtags, cashtags, bot commands, or phone numbers) in the text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skip_entity_detection: Option<bool>,
}

/// `InputRichMessageContent` — see the [official definition](https://core.telegram.org/bots/api#inputrichmessagecontent).
/// Represents the content of a rich message to be sent as the result of an inline query.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InputRichMessageContent {
    /// The message to be sent. Only previously uploaded files may be used in the message.
    pub rich_message: InputRichMessage,
}

/// `InputRichMessageMedia` — see the [official definition](https://core.telegram.org/bots/api#inputrichmessagemedia).
/// Describes a media element embedded in an outgoing rich message.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichMessageMedia {
    /// Unique identifier of the media used in a tg://photo?id= , tg://video?id= , tg://document?id= , or
    /// tg://audio?id= link. 1-64 characters, only A-Z , a-z , 0-9 , _ and - are allowed.
    pub id: String,
    /// The media to be sent. Everything except the media itself and its properties is ignored.
    pub media: InputMediaAnimationUnion,
}

/// `InputSticker` — see the [official definition](https://core.telegram.org/bots/api#inputsticker).
/// This object describes a sticker to be added to a sticker set.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InputSticker {
    /// The added sticker. Pass a file_id as a String to send a file that already exists on the Telegram
    /// servers, pass an HTTP URL as a String for Telegram to get a file from the Internet, or pass
    /// “attach://<file_attach_name>” to upload a new file using multipart/form-data under
    /// <file_attach_name> name. Animated and video stickers can't be uploaded via HTTP URL. More
    /// information on Sending Files »
    pub sticker: crate::input_file::InputFile,
    /// Format of the added sticker, must be one of “static” for a .WEBP or .PNG image, “animated” for a
    /// .TGS animation, “video” for a .WEBM video
    pub format: String,
    /// List of 1-20 emoji associated with the sticker
    pub emoji_list: Vec<String>,
    /// Optional . Position where the mask should be placed on faces. For “mask” stickers only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask_position: Option<MaskPosition>,
    /// Optional . List of 0-20 search keywords for the sticker with total length of up to 64 characters.
    /// For “regular” and “custom_emoji” stickers only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keywords: Option<Vec<String>>,
}

/// `InputStoryContentPhoto` — see the [official definition](https://core.telegram.org/bots/api#inputstorycontentphoto).
/// Describes a photo to post as a story.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputStoryContentPhoto {
    /// Type of the content, must be photo
    pub r#type: String,
    /// The photo to post as a story. The photo must be of the size 1080x1920 and must not exceed 10 MB.
    /// The photo can't be reused and can only be uploaded as a new file, so you can pass
    /// “attach://<file_attach_name>” if the photo was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files »
    pub photo: crate::input_file::InputFile,
}

impl Default for InputStoryContentPhoto {
    fn default() -> Self {
        Self {
            r#type: "photo".to_owned(),
            photo: Default::default(),
        }
    }
}

/// `InputStoryContentVideo` — see the [official definition](https://core.telegram.org/bots/api#inputstorycontentvideo).
/// Describes a video to post as a story.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputStoryContentVideo {
    /// Type of the content, must be video
    pub r#type: String,
    /// The video to post as a story. The video must be of the size 720x1280, streamable, encoded with
    /// H.265 codec, with key frames added each second in the MPEG4 format, and must not exceed 30 MB. The
    /// video can't be reused and can only be uploaded as a new file, so you can pass
    /// “attach://<file_attach_name>” if the video was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files »
    pub video: crate::input_file::InputFile,
    /// Optional . Precise duration of the video in seconds; 0-60
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    /// Optional . Timestamp in seconds of the frame that will be used as the static cover for the story.
    /// Defaults to 0.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover_frame_timestamp: Option<f64>,
    /// Optional . Pass True if the video has no sound
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_animation: Option<bool>,
}

impl Default for InputStoryContentVideo {
    fn default() -> Self {
        Self {
            r#type: "video".to_owned(),
            video: Default::default(),
            duration: None,
            cover_frame_timestamp: None,
            is_animation: None,
        }
    }
}

/// `InputTextMessageContent` — see the [official definition](https://core.telegram.org/bots/api#inputtextmessagecontent).
/// Represents the content of a text message to be sent as the result of an inline query.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InputTextMessageContent {
    /// Text of the message to be sent, 1-4096 characters
    pub message_text: String,
    /// Optional . Mode for parsing entities in the message text. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional . List of special entities that appear in message text, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<MessageEntity>>,
    /// Optional . Link preview generation options for the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_preview_options: Option<LinkPreviewOptions>,
}

/// `InputVenueMessageContent` — see the [official definition](https://core.telegram.org/bots/api#inputvenuemessagecontent).
/// Represents the content of a venue message to be sent as the result of an inline query.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InputVenueMessageContent {
    /// Latitude of the venue in degrees
    pub latitude: f64,
    /// Longitude of the venue in degrees
    pub longitude: f64,
    /// Name of the venue
    pub title: String,
    /// Address of the venue
    pub address: String,
    /// Optional . Foursquare identifier of the venue, if known
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_id: Option<String>,
    /// Optional . Foursquare type of the venue, if known. (For example, “arts_entertainment/default”,
    /// “arts_entertainment/aquarium” or “food/icecream”.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_type: Option<String>,
    /// Optional . Google Places identifier of the venue
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_id: Option<String>,
    /// Optional . Google Places type of the venue. (See supported types .)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_type: Option<String>,
}

/// `Invoice` — see the [official definition](https://core.telegram.org/bots/api#invoice).
/// This object contains basic information about an invoice.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Invoice {
    /// Product name
    pub title: String,
    /// Product description
    pub description: String,
    /// Unique bot deep-linking parameter that can be used to generate this invoice
    pub start_parameter: String,
    /// Three-letter ISO 4217 currency code, or “XTR” for payments in Telegram Stars
    pub currency: String,
    /// Total price in the smallest units of the currency (integer, not float/double). For example, for a
    /// price of US$ 1.45 pass amount = 145 . See the exp parameter in currencies.json , it shows the
    /// number of digits past the decimal point for each currency (2 for the majority of currencies).
    pub total_amount: i64,
}

/// `KeyboardButton` — see the [official definition](https://core.telegram.org/bots/api#keyboardbutton).
/// This object represents one button of the reply keyboard. At most one of the fields other than text
/// , icon_custom_emoji_id , and style must be used to specify the type of the button. For simple text
/// buttons, String can be used instead of this object to specify the button text.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KeyboardButton {
    /// Text of the button. If none of the fields other than text , icon_custom_emoji_id , and style are
    /// used, it will be sent as a message when the button is pressed.
    pub text: String,
    /// Optional . Unique identifier of the custom emoji shown before the text of the button. Can only be
    /// used by bots that purchased additional usernames on Fragment or in the messages directly sent by
    /// the bot to private, group and supergroup chats if the owner of the bot has a Telegram Premium
    /// subscription.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_custom_emoji_id: Option<String>,
    /// Optional . Style of the button. Must be one of “danger” (red), “success” (green) or “primary”
    /// (blue). If omitted, then an app-specific style is used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// Optional . If specified, pressing the button will open a list of suitable users. Identifiers of
    /// selected users will be sent to the bot in a “users_shared” service message. Available in private
    /// chats only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_users: Option<KeyboardButtonRequestUsers>,
    /// Optional . If specified, pressing the button will open a list of suitable chats. Tapping on a chat
    /// will send its identifier to the bot in a “chat_shared” service message. Available in private chats
    /// only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_chat: Option<KeyboardButtonRequestChat>,
    /// Optional . If specified, pressing the button will ask the user to create and share a bot that will
    /// be managed by the current bot. Available for bots that enabled management of other bots in the
    /// @BotFather Mini App. Available in private chats only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_managed_bot: Option<KeyboardButtonRequestManagedBot>,
    /// Optional . If True , the user's phone number will be sent as a contact when the button is pressed.
    /// Available in private chats only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_contact: Option<bool>,
    /// Optional . If True , the user's current location will be sent when the button is pressed.
    /// Available in private chats only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_location: Option<bool>,
    /// Optional . If specified, the user will be asked to create a poll and send it to the bot when the
    /// button is pressed. Available in private chats only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_poll: Option<KeyboardButtonPollType>,
    /// Optional . If specified, the described Web App will be launched when the button is pressed. The
    /// Web App will be able to send a “web_app_data” service message. Available in private chats only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_app: Option<WebAppInfo>,
}

/// `KeyboardButtonPollType` — see the [official definition](https://core.telegram.org/bots/api#keyboardbuttonpolltype).
/// This object represents type of a poll, which is allowed to be created and sent when the
/// corresponding button is pressed.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KeyboardButtonPollType {
    /// Optional . If quiz is passed, the user will be allowed to create only polls in the quiz mode. If
    /// regular is passed, only regular polls will be allowed. Otherwise, the user will be allowed to
    /// create a poll of any type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}

/// `KeyboardButtonRequestChat` — see the [official definition](https://core.telegram.org/bots/api#keyboardbuttonrequestchat).
/// This object defines the criteria used to request a suitable chat. Information about the selected
/// chat will be shared with the bot when the corresponding button is pressed. The bot will be granted
/// requested rights in the chat if appropriate. More about requesting chats » .
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KeyboardButtonRequestChat {
    /// Signed 32-bit identifier of the request, which will be received back in the ChatShared object.
    /// Must be unique within the message.
    pub request_id: i64,
    /// Pass True to request a channel chat, pass False to request a group or a supergroup chat
    pub chat_is_channel: bool,
    /// Optional . Pass True to request a forum supergroup, pass False to request a non-forum chat. If not
    /// specified, no additional restrictions are applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_is_forum: Option<bool>,
    /// Optional . Pass True to request a supergroup or a channel with a username, pass False to request a
    /// chat without a username. If not specified, no additional restrictions are applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_has_username: Option<bool>,
    /// Optional . Pass True to request a chat owned by the user. Otherwise, no additional restrictions
    /// are applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_is_created: Option<bool>,
    /// Optional . A JSON-serialized object listing the required administrator rights of the user in the
    /// chat. The rights must be a superset of bot_administrator_rights . If not specified, no additional
    /// restrictions are applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_administrator_rights: Option<ChatAdministratorRights>,
    /// Optional . A JSON-serialized object listing the required administrator rights of the bot in the
    /// chat. The rights must be a subset of user_administrator_rights . If not specified, no additional
    /// restrictions are applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bot_administrator_rights: Option<ChatAdministratorRights>,
    /// Optional . Pass True to request a chat with the bot as a member. Otherwise, no additional
    /// restrictions are applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bot_is_member: Option<bool>,
    /// Optional . Pass True to request the chat's title
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_title: Option<bool>,
    /// Optional . Pass True to request the chat's username
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_username: Option<bool>,
    /// Optional . Pass True to request the chat's photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_photo: Option<bool>,
}

/// `KeyboardButtonRequestManagedBot` — see the [official definition](https://core.telegram.org/bots/api#keyboardbuttonrequestmanagedbot).
/// This object defines the parameters for the creation of a managed bot. Information about the
/// created bot will be shared with the bot using the update managed_bot and a Message with the field
/// managed_bot_created .
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KeyboardButtonRequestManagedBot {
    /// Signed 32-bit identifier of the request. Must be unique within the message.
    pub request_id: i64,
    /// Optional . Suggested name for the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_name: Option<String>,
    /// Optional . Suggested username for the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_username: Option<String>,
}

/// `KeyboardButtonRequestUsers` — see the [official definition](https://core.telegram.org/bots/api#keyboardbuttonrequestusers).
/// This object defines the criteria used to request suitable users. Information about the selected
/// users will be shared with the bot when the corresponding button is pressed. More about requesting
/// users »
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KeyboardButtonRequestUsers {
    /// Signed 32-bit identifier of the request that will be received back in the UsersShared object. Must
    /// be unique within the message.
    pub request_id: i64,
    /// Optional . Pass True to request bots, pass False to request regular users. If not specified, no
    /// additional restrictions are applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_is_bot: Option<bool>,
    /// Optional . Pass True to request premium users, pass False to request non-premium users. If not
    /// specified, no additional restrictions are applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_is_premium: Option<bool>,
    /// Optional . The maximum number of users to be selected; 1-10. Defaults to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_quantity: Option<i64>,
    /// Optional . Pass True to request the users' first and last names
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_name: Option<bool>,
    /// Optional . Pass True to request the users' usernames
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_username: Option<bool>,
    /// Optional . Pass True to request the users' photos
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_photo: Option<bool>,
}

/// `LabeledPrice` — see the [official definition](https://core.telegram.org/bots/api#labeledprice).
/// This object represents a portion of the price for goods or services.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LabeledPrice {
    /// Portion label
    pub label: String,
    /// Price of the product in the smallest units of the currency (integer, not float/double). For
    /// example, for a price of US$ 1.45 pass amount = 145 . See the exp parameter in currencies.json , it
    /// shows the number of digits past the decimal point for each currency (2 for the majority of
    /// currencies).
    pub amount: i64,
}

/// `Link` — see the [official definition](https://core.telegram.org/bots/api#link).
/// Represents an HTTP link.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Link {
    /// URL of the link
    pub url: String,
}

/// `LinkPreviewOptions` — see the [official definition](https://core.telegram.org/bots/api#linkpreviewoptions).
/// Describes the options used for link preview generation.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LinkPreviewOptions {
    /// Optional . True , if the link preview is disabled
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_disabled: Option<bool>,
    /// Optional . URL to use for the link preview. If empty, then the first URL found in the message text
    /// will be used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Optional . True , if the media in the link preview is supposed to be shrunk; ignored if the URL
    /// isn't explicitly specified or media size change isn't supported for the preview
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefer_small_media: Option<bool>,
    /// Optional . True , if the media in the link preview is supposed to be enlarged; ignored if the URL
    /// isn't explicitly specified or media size change isn't supported for the preview
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefer_large_media: Option<bool>,
    /// Optional . True , if the link preview must be shown above the message text; otherwise, the link
    /// preview will be shown below the message text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_above_text: Option<bool>,
}

/// `LivePhoto` — see the [official definition](https://core.telegram.org/bots/api#livephoto).
/// This object represents a live photo.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LivePhoto {
    /// Optional . Available sizes of the corresponding static photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<Vec<PhotoSize>>,
    /// Identifier for the video file which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for the video file which is supposed to be the same over time and for different
    /// bots. Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Video width as defined by the sender
    pub width: i64,
    /// Video height as defined by the sender
    pub height: i64,
    /// Duration of the video in seconds as defined by the sender
    pub duration: i64,
    /// Optional . MIME type of the file as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// Optional . File size in bytes. It can be bigger than 2^31 and some programming languages may have
    /// difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed
    /// 64-bit integer or double-precision float type are safe for storing this value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}

/// `Location` — see the [official definition](https://core.telegram.org/bots/api#location).
/// This object represents a point on the map.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Location {
    /// Latitude as defined by the sender
    pub latitude: f64,
    /// Longitude as defined by the sender
    pub longitude: f64,
    /// Optional . The radius of uncertainty for the location, measured in meters; 0-1500
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_accuracy: Option<f64>,
    /// Optional . Time relative to the message sending date, during which the location can be updated; in
    /// seconds. For active live locations only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_period: Option<i64>,
    /// Optional . The direction in which user is moving, in degrees; 1-360. For active live locations
    /// only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<i64>,
    /// Optional . The maximum distance for proximity alerts about approaching another chat member, in
    /// meters. For sent live locations only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proximity_alert_radius: Option<i64>,
}

/// `LocationAddress` — see the [official definition](https://core.telegram.org/bots/api#locationaddress).
/// Describes the physical address of a location.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LocationAddress {
    /// The two-letter ISO 3166-1 alpha-2 country code of the country where the location is located
    pub country_code: String,
    /// Optional . State of the location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Optional . City of the location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// Optional . Street address of the location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
}

/// `LoginUrl` — see the [official definition](https://core.telegram.org/bots/api#loginurl).
/// This object represents a parameter of the inline keyboard button used to automatically authorize a
/// user. It serves as a great replacement for the Telegram Login Widget when the user is coming from
/// Telegram. All the user needs to do is tap/click a button and confirm that they want to log in:
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LoginUrl {
    /// An HTTPS URL to be opened with user authorization data added to the query string when the button
    /// is pressed. If the user refuses to provide authorization data, the original URL without
    /// information about the user will be opened. The data added is the same as described in Receiving
    /// authorization data . NOTE: You must always check the hash of the received data to verify the
    /// authentication and the integrity of the data as described in Checking authorization .
    pub url: String,
    /// Optional . New text of the button in forwarded messages
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forward_text: Option<String>,
    /// Optional . Username of a bot, which will be used for user authorization; not supported in
    /// RichMessageButton . See Setting up a bot for more details. If not specified, the current bot's
    /// username will be assumed. The url 's domain must be the same as the domain linked with the bot.
    /// See Linking your domain to the bot for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bot_username: Option<String>,
    /// Optional . Pass True to request the permission for your bot to send messages to the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_write_access: Option<bool>,
}

/// `ManagedBotCreated` — see the [official definition](https://core.telegram.org/bots/api#managedbotcreated).
/// This object contains information about the bot that was created to be managed by the current bot.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ManagedBotCreated {
    /// Information about the bot. The bot's token can be fetched using the method getManagedBotToken .
    pub bot: User,
}

/// `ManagedBotUpdated` — see the [official definition](https://core.telegram.org/bots/api#managedbotupdated).
/// This object contains information about the creation, token update, or owner update of a bot that
/// is managed by the current bot.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ManagedBotUpdated {
    /// User that created the bot
    pub user: User,
    /// Information about the bot. Token of the bot can be fetched using the method getManagedBotToken .
    pub bot: User,
}

/// `MaskPosition` — see the [official definition](https://core.telegram.org/bots/api#maskposition).
/// This object describes the position on faces where a mask should be placed by default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MaskPosition {
    /// The part of the face relative to which the mask should be placed. One of “forehead”, “eyes”,
    /// “mouth”, or “chin”.
    pub point: String,
    /// Shift by X-axis measured in widths of the mask scaled to the face size, from left to right. For
    /// example, choosing -1.0 will place mask just to the left of the default mask position.
    pub x_shift: f64,
    /// Shift by Y-axis measured in heights of the mask scaled to the face size, from top to bottom. For
    /// example, 1.0 will place the mask just below the default mask position.
    pub y_shift: f64,
    /// Mask scaling coefficient. For example, 2.0 means double size.
    pub scale: f64,
}

/// `MenuButtonCommands` — see the [official definition](https://core.telegram.org/bots/api#menubuttoncommands).
/// Represents a menu button, which opens the bot's list of commands.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MenuButtonCommands {
    /// Type of the button, must be commands
    pub r#type: String,
}

impl Default for MenuButtonCommands {
    fn default() -> Self {
        Self {
            r#type: "commands".to_owned(),
        }
    }
}

/// `MenuButtonDefault` — see the [official definition](https://core.telegram.org/bots/api#menubuttondefault).
/// Describes that no specific value for the menu button was set.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MenuButtonDefault {
    /// Type of the button, must be default
    pub r#type: String,
}

impl Default for MenuButtonDefault {
    fn default() -> Self {
        Self {
            r#type: "default".to_owned(),
        }
    }
}

/// `MenuButtonWebApp` — see the [official definition](https://core.telegram.org/bots/api#menubuttonwebapp).
/// Represents a menu button, which launches a Web App .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MenuButtonWebApp {
    /// Type of the button, must be web_app
    pub r#type: String,
    /// Text on the button
    pub text: String,
    /// Description of the Web App that will be launched when the user presses the button. The Web App
    /// will be able to send an arbitrary message on behalf of the user using the method answerWebAppQuery
    /// . Alternatively, a t.me link to a Web App of the bot can be specified in the object instead of the
    /// Web App's URL, in which case the Web App will be opened as if the user pressed the link.
    pub web_app: WebAppInfo,
}

impl Default for MenuButtonWebApp {
    fn default() -> Self {
        Self {
            r#type: "web_app".to_owned(),
            text: Default::default(),
            web_app: Default::default(),
        }
    }
}

/// `Message` — see the [official definition](https://core.telegram.org/bots/api#message).
/// This object represents a message.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Message {
    /// Unique message identifier inside this chat; 0 for ephemeral messages. In specific instances (e.g.,
    /// a message containing a video sent to a big chat), the server might automatically schedule a
    /// message instead of sending it immediately. In such cases, this field will be 0 and the relevant
    /// message will be unusable until it is actually sent.
    pub message_id: i64,
    /// Optional . Unique identifier of a message thread or forum topic to which the message belongs; for
    /// supergroups and private chats only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Optional . Information about the direct messages chat topic that contains the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic: Option<DirectMessagesTopic>,
    /// Optional . Sender of the message; may be empty for messages sent to channels. For backward
    /// compatibility, if the message was sent on behalf of a chat, the field contains a fake sender user
    /// in non-channel chats.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<User>,
    /// Optional . Sender of the message when sent on behalf of a chat. For example, the supergroup itself
    /// for messages sent by its anonymous administrators or a linked channel for messages automatically
    /// forwarded to the channel's discussion group. For backward compatibility, if the message was sent
    /// on behalf of a chat, the field from contains a fake sender user in non-channel chats.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_chat: Option<Chat>,
    /// Optional . If the sender of the message boosted the chat, the number of boosts added by the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_boost_count: Option<i64>,
    /// Optional . The bot that actually sent the message on behalf of the business account. Available
    /// only for outgoing messages sent on behalf of the connected business account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_business_bot: Option<User>,
    /// Optional . Tag or custom title of the sender of the message; for supergroups only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_tag: Option<String>,
    /// Optional . For ephemeral messages, the user who received the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receiver_user: Option<User>,
    /// Optional . For ephemeral messages, identifier of the ephemeral message inside this chat. The
    /// identifier may be reused for another ephemeral message after the message is deleted or expires.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_id: Option<i64>,
    /// Date the message was sent in Unix time. It is always a positive number, representing a valid date.
    pub date: i64,
    /// Optional . The unique identifier for the guest query. Use this identifier with the method
    /// answerGuestQuery to send a response message. If non-empty, the message belongs to the chat where
    /// the guest bot was summoned, which may not coincide with other existing bot chats sharing the same
    /// identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_query_id: Option<String>,
    /// Optional . Unique identifier of the business connection from which the message was received. If
    /// non-empty, the message belongs to a chat of the corresponding business account that is independent
    /// from any potential bot chat which might share the same identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Chat the message belongs to
    pub chat: Chat,
    /// Optional . Information about the original message for forwarded messages
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forward_origin: Option<MessageOrigin>,
    /// Optional . True , if the message is sent to a topic in a forum supergroup or a private chat with
    /// the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_topic_message: Option<bool>,
    /// Optional . True , if the message is a channel post that was automatically forwarded to the
    /// connected discussion group
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_automatic_forward: Option<bool>,
    /// Optional . For replies in the same chat and message thread, the original message. Note that the
    /// Message object in this field will not contain further reply_to_message fields even if it itself is
    /// a reply. If the message is a reply to an ephemeral message, then this field may be omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_message: Option<Box<Message>>,
    /// Optional . Information about the message that is being replied to, which may come from another
    /// chat or forum topic
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_reply: Option<ExternalReplyInfo>,
    /// Optional . For replies that quote part of the original message, the quoted part of the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<TextQuote>,
    /// Optional . For replies to a story, the original story
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_story: Option<Story>,
    /// Optional . Identifier of the specific checklist task that is being replied to
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_checklist_task_id: Option<i64>,
    /// Optional . Persistent identifier of the specific poll option that is being replied to
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_poll_option_id: Option<String>,
    /// Optional . Bot through which the message was sent
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via_bot: Option<User>,
    /// Optional . For a message sent by a guest bot, this is the user whose original message triggered
    /// the bot's response
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_bot_caller_user: Option<User>,
    /// Optional . For a message sent by a guest bot, this is the chat whose original message triggered
    /// the bot's response
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_bot_caller_chat: Option<Chat>,
    /// Optional . Date the message was last edited in Unix time
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edit_date: Option<i64>,
    /// Optional . True , if the message can't be forwarded
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_protected_content: Option<bool>,
    /// Optional . True , if the message was sent by an implicit action, for example, as an away or a
    /// greeting business message, or as a scheduled message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_from_offline: Option<bool>,
    /// Optional . True , if the message is a paid post. Note that such posts must not be deleted for 24
    /// hours to receive the payment and can't be edited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_paid_post: Option<bool>,
    /// Optional . The unique identifier inside this chat of a media message group this message belongs to
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_group_id: Option<String>,
    /// Optional . Signature of the post author for messages in channels, or the custom title of an
    /// anonymous group administrator
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author_signature: Option<String>,
    /// Optional . The number of Telegram Stars that were paid by the sender of the message to send it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_star_count: Option<i64>,
    /// Optional . For text messages, the actual UTF-8 text of the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Optional . For text messages, special entities like usernames, URLs, bot commands, etc. that
    /// appear in the text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<MessageEntity>>,
    /// Optional . Options used for link preview generation for the message, if it is a text message and
    /// link preview options were changed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_preview_options: Option<LinkPreviewOptions>,
    /// Optional . Information about suggested post parameters if the message is a suggested post in a
    /// channel direct messages chat. If the message is an approved or declined suggested post, then it
    /// can't be edited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_info: Option<SuggestedPostInfo>,
    /// Optional . Unique identifier of the message effect added to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect_id: Option<String>,
    /// Optional . Message is a rich formatted message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rich_message: Option<RichMessage>,
    /// Optional . Message is an animation, information about the animation. For backward compatibility,
    /// when this field is set, the document field will also be set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<Animation>,
    /// Optional . Message is an audio file, information about the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<Audio>,
    /// Optional . Message is a general file, information about the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<Document>,
    /// Optional . Message is a live photo, information about the live photo. For backward compatibility,
    /// when this field is set, the photo field will also be set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_photo: Option<LivePhoto>,
    /// Optional . Message contains paid media; information about the paid media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_media: Option<PaidMediaInfo>,
    /// Optional . Message is a photo, available sizes of the photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<Vec<PhotoSize>>,
    /// Optional . Message is a sticker, information about the sticker
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sticker: Option<Sticker>,
    /// Optional . Message is a forwarded story
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<Story>,
    /// Optional . Message is a video, information about the video
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<Video>,
    /// Optional . Message is a video note , information about the video message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_note: Option<VideoNote>,
    /// Optional . Message is a voice message, information about the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<Voice>,
    /// Optional . Caption for the animation, audio, document, paid media, photo, video or voice
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional . For messages with a caption, special entities like usernames, URLs, bot commands, etc.
    /// that appear in the caption
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional . True , if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional . True , if the message media is covered by a spoiler animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_media_spoiler: Option<bool>,
    /// Optional . Message is a checklist
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist: Option<Checklist>,
    /// Optional . Message is a shared contact, information about the contact
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact: Option<Contact>,
    /// Optional . Message is a dice with random value
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dice: Option<Dice>,
    /// Optional . Message is a game, information about the game. More about games »
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<Game>,
    /// Optional . Message is a native poll, information about the poll
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll: Option<Poll>,
    /// Optional . Message is a venue, information about the venue. For backward compatibility, when this
    /// field is set, the location field will also be set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub venue: Option<Venue>,
    /// Optional . Message is a shared location, information about the location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
    /// Optional . New members that were added to the group or supergroup and information about them (the
    /// bot itself may be one of these members)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_chat_members: Option<Vec<User>>,
    /// Optional . A member was removed from the group, information about them (this member may be the bot
    /// itself)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_chat_member: Option<User>,
    /// Optional . Service message: chat owner has left
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_owner_left: Option<ChatOwnerLeft>,
    /// Optional . Service message: chat owner has changed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_owner_changed: Option<ChatOwnerChanged>,
    /// Optional . A chat title was changed to this value
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_chat_title: Option<String>,
    /// Optional . A chat photo was change to this value
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_chat_photo: Option<Vec<PhotoSize>>,
    /// Optional . Service message: the chat photo was deleted
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delete_chat_photo: Option<bool>,
    /// Optional . Service message: the group has been created
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_chat_created: Option<bool>,
    /// Optional . Service message: the supergroup has been created. This field can't be received in a
    /// message coming through updates, because bot can't be a member of a supergroup when it is created.
    /// It can only be found in reply_to_message if someone replies to a very first message in a directly
    /// created supergroup.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supergroup_chat_created: Option<bool>,
    /// Optional . Service message: the channel has been created. This field can't be received in a
    /// message coming through updates, because bot can't be a member of a channel when it is created. It
    /// can only be found in reply_to_message if someone replies to a very first message in a channel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel_chat_created: Option<bool>,
    /// Optional . Service message: auto-delete timer settings changed in the chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_auto_delete_timer_changed: Option<MessageAutoDeleteTimerChanged>,
    /// Optional . The group has been migrated to a supergroup with the specified identifier. This number
    /// may have more than 32 significant bits and some programming languages may have difficulty/silent
    /// defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or
    /// double-precision float type are safe for storing this identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub migrate_to_chat_id: Option<i64>,
    /// Optional . The supergroup has been migrated from a group with the specified identifier. This
    /// number may have more than 32 significant bits and some programming languages may have
    /// difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed
    /// 64-bit integer or double-precision float type are safe for storing this identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub migrate_from_chat_id: Option<i64>,
    /// Optional . Specified message was pinned. Note that the Message object in this field will not
    /// contain further reply_to_message fields even if it itself is a reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned_message: Option<Box<MaybeInaccessibleMessage>>,
    /// Optional . Message is an invoice for a payment , information about the invoice. More about
    /// payments »
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoice: Option<Invoice>,
    /// Optional . Message is a service message about a successful payment, information about the payment.
    /// More about payments »
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub successful_payment: Option<SuccessfulPayment>,
    /// Optional . Message is a service message about a refunded payment, information about the payment.
    /// More about payments »
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refunded_payment: Option<RefundedPayment>,
    /// Optional . Service message: users were shared with the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub users_shared: Option<UsersShared>,
    /// Optional . Service message: a chat was shared with the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_shared: Option<ChatShared>,
    /// Optional . Service message: a regular gift was sent or received
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift: Option<GiftInfo>,
    /// Optional . Service message: a unique gift was sent or received
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_gift: Option<UniqueGiftInfo>,
    /// Optional . Service message: upgrade of a gift was purchased after the gift was sent
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift_upgrade_sent: Option<GiftInfo>,
    /// Optional . The domain name of the website on which the user has logged in. More about Telegram
    /// Login »
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connected_website: Option<String>,
    /// Optional . Service message: the user allowed the bot to write messages after adding it to the
    /// attachment or side menu, launching a Web App from a link, or accepting an explicit request from a
    /// Web App sent by the method requestWriteAccess
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub write_access_allowed: Option<WriteAccessAllowed>,
    /// Optional . Telegram Passport data
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passport_data: Option<PassportData>,
    /// Optional . Service message: a user in the chat triggered another user's proximity alert while
    /// sharing Live Location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proximity_alert_triggered: Option<ProximityAlertTriggered>,
    /// Optional . Service message: user boosted the chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boost_added: Option<ChatBoostAdded>,
    /// Optional . Service message: chat background set
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_background_set: Option<ChatBackground>,
    /// Optional . Service message: some tasks in a checklist were marked as done or not done
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_tasks_done: Option<Box<ChecklistTasksDone>>,
    /// Optional . Service message: tasks were added to a checklist
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_tasks_added: Option<Box<ChecklistTasksAdded>>,
    /// Optional . Service message: chat or bot added to a Community
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community_chat_added: Option<CommunityChatAdded>,
    /// Optional . Service message: chat was joined by a user from a Community
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community_chat_joined: Option<CommunityChatJoined>,
    /// Optional . Service message: chat or bot removed from a Community
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community_chat_removed: Option<CommunityChatRemoved>,
    /// Optional . Service message: the price for paid messages in the corresponding direct messages chat
    /// of a channel has changed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direct_message_price_changed: Option<DirectMessagePriceChanged>,
    /// Optional . Service message: forum topic created
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forum_topic_created: Option<ForumTopicCreated>,
    /// Optional . Service message: forum topic edited
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forum_topic_edited: Option<ForumTopicEdited>,
    /// Optional . Service message: forum topic closed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forum_topic_closed: Option<ForumTopicClosed>,
    /// Optional . Service message: forum topic reopened
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forum_topic_reopened: Option<ForumTopicReopened>,
    /// Optional . Service message: the 'General' forum topic hidden
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub general_forum_topic_hidden: Option<GeneralForumTopicHidden>,
    /// Optional . Service message: the 'General' forum topic unhidden
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub general_forum_topic_unhidden: Option<GeneralForumTopicUnhidden>,
    /// Optional . Service message: a scheduled giveaway was created
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway_created: Option<GiveawayCreated>,
    /// Optional . The message is a scheduled giveaway message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway: Option<Giveaway>,
    /// Optional . A giveaway with public winners was completed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway_winners: Option<GiveawayWinners>,
    /// Optional . Service message: a giveaway without public winners was completed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway_completed: Option<Box<GiveawayCompleted>>,
    /// Optional . Service message: user created a bot that will be managed by the current bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub managed_bot_created: Option<ManagedBotCreated>,
    /// Optional . Service message: the price for paid messages has changed in the chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_message_price_changed: Option<PaidMessagePriceChanged>,
    /// Optional . Service message: answer option was added to a poll
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_option_added: Option<Box<PollOptionAdded>>,
    /// Optional . Service message: answer option was deleted from a poll
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_option_deleted: Option<Box<PollOptionDeleted>>,
    /// Optional . Service message: a suggested post was approved
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_approved: Option<Box<SuggestedPostApproved>>,
    /// Optional . Service message: approval of a suggested post has failed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_approval_failed: Option<Box<SuggestedPostApprovalFailed>>,
    /// Optional . Service message: a suggested post was declined
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_declined: Option<Box<SuggestedPostDeclined>>,
    /// Optional . Service message: payment for a suggested post was received
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_paid: Option<Box<SuggestedPostPaid>>,
    /// Optional . Service message: payment for a suggested post was refunded
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_refunded: Option<Box<SuggestedPostRefunded>>,
    /// Optional . Service message: video chat scheduled
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_chat_scheduled: Option<VideoChatScheduled>,
    /// Optional . Service message: video chat started
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_chat_started: Option<VideoChatStarted>,
    /// Optional . Service message: video chat ended
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_chat_ended: Option<VideoChatEnded>,
    /// Optional . Service message: new participants invited to a video chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_chat_participants_invited: Option<VideoChatParticipantsInvited>,
    /// Optional . Service message: data sent by a Web App
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_app_data: Option<WebAppData>,
    /// Optional . Inline keyboard attached to the message. login_url buttons are represented as ordinary
    /// url buttons.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
}

/// `MessageAutoDeleteTimerChanged` — see the [official definition](https://core.telegram.org/bots/api#messageautodeletetimerchanged).
/// This object represents a service message about a change in auto-delete timer settings.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MessageAutoDeleteTimerChanged {
    /// New auto-delete time for messages in the chat; in seconds
    pub message_auto_delete_time: i64,
}

/// `MessageEntity` — see the [official definition](https://core.telegram.org/bots/api#messageentity).
/// This object represents one special entity in a text message. For example, hashtags, usernames,
/// URLs, etc.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MessageEntity {
    /// Type of the entity. Currently, can be “mention” ( @username ), “hashtag” ( #hashtag or
    /// #hashtag@chatusername ), “cashtag” ( $USD or $USD@chatusername ), “bot_command” ( /start@jobs_bot
    /// ), “url” ( https://telegram.org ), “email” ( do-not-reply@telegram.org ), “phone_number” (
    /// +1-212-555-0123 ), “bold” ( bold text ), “italic” ( italic text ), “underline” (underlined text),
    /// “strikethrough” (strikethrough text), “spoiler” (spoiler message), “blockquote” (block quotation),
    /// “expandable_blockquote” (collapsed-by-default block quotation), “code” (monowidth string), “pre”
    /// (monowidth block), “text_link” (for clickable text URLs), “text_mention” (for users without
    /// usernames ), “custom_emoji” (for inline custom emoji stickers), or “date_time” (for formatted date
    /// and time).
    pub r#type: String,
    /// Offset in UTF-16 code units to the start of the entity
    pub offset: i64,
    /// Length of the entity in UTF-16 code units
    pub length: i64,
    /// Optional . For “text_link” only, URL that will be opened after user taps on the text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Optional . For “text_mention” only, the mentioned user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// Optional . For “pre” only, the programming language of the entity text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Optional . For “custom_emoji” only, unique identifier of the custom emoji. Use
    /// getCustomEmojiStickers to get full information about the sticker.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_emoji_id: Option<String>,
    /// Optional . For “date_time” only, the Unix time associated with the entity
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unix_time: Option<i64>,
    /// Optional . For “date_time” only, the string that defines the formatting of the date and time. See
    /// date-time entity formatting for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_time_format: Option<String>,
}

/// `MessageGenerationStopped` — see the [official definition](https://core.telegram.org/bots/api#messagegenerationstopped).
/// This object describes an update about a user stopping message generation.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MessageGenerationStopped {
    /// Chat in which the message is generated
    pub chat: Chat,
    /// Optional . Unique identifier of the message thread in which the message is generated
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Unique identifier of the message draft which was stopped
    pub draft_id: i64,
}

/// `MessageId` — see the [official definition](https://core.telegram.org/bots/api#messageid).
/// This object represents a unique message identifier.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MessageId {
    /// Unique message identifier. In specific instances (e.g., message containing a video sent to a big
    /// chat), the server might automatically schedule a message instead of sending it immediately. In
    /// such cases, this field will be 0 and the relevant message will be unusable until it is actually
    /// sent.
    pub message_id: i64,
}

/// `MessageOriginChannel` — see the [official definition](https://core.telegram.org/bots/api#messageoriginchannel).
/// The message was originally sent to a channel chat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MessageOriginChannel {
    /// Type of the message origin, always “channel”
    pub r#type: String,
    /// Date the message was sent originally in Unix time
    pub date: i64,
    /// Channel chat to which the message was originally sent
    pub chat: Chat,
    /// Unique message identifier inside the chat
    pub message_id: i64,
    /// Optional . Signature of the original post author
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author_signature: Option<String>,
}

impl Default for MessageOriginChannel {
    fn default() -> Self {
        Self {
            r#type: "channel".to_owned(),
            date: Default::default(),
            chat: Default::default(),
            message_id: Default::default(),
            author_signature: None,
        }
    }
}

/// `MessageOriginChat` — see the [official definition](https://core.telegram.org/bots/api#messageoriginchat).
/// The message was originally sent on behalf of a chat to a group chat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MessageOriginChat {
    /// Type of the message origin, always “chat”
    pub r#type: String,
    /// Date the message was sent originally in Unix time
    pub date: i64,
    /// Chat that sent the message originally
    pub sender_chat: Chat,
    /// Optional . For messages originally sent by an anonymous chat administrator, original message
    /// author signature
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author_signature: Option<String>,
}

impl Default for MessageOriginChat {
    fn default() -> Self {
        Self {
            r#type: "chat".to_owned(),
            date: Default::default(),
            sender_chat: Default::default(),
            author_signature: None,
        }
    }
}

/// `MessageOriginHiddenUser` — see the [official definition](https://core.telegram.org/bots/api#messageoriginhiddenuser).
/// The message was originally sent by an unknown user.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MessageOriginHiddenUser {
    /// Type of the message origin, always “hidden_user”
    pub r#type: String,
    /// Date the message was sent originally in Unix time
    pub date: i64,
    /// Name of the user that sent the message originally
    pub sender_user_name: String,
}

impl Default for MessageOriginHiddenUser {
    fn default() -> Self {
        Self {
            r#type: "hidden_user".to_owned(),
            date: Default::default(),
            sender_user_name: Default::default(),
        }
    }
}

/// `MessageOriginUser` — see the [official definition](https://core.telegram.org/bots/api#messageoriginuser).
/// The message was originally sent by a known user.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MessageOriginUser {
    /// Type of the message origin, always “user”
    pub r#type: String,
    /// Date the message was sent originally in Unix time
    pub date: i64,
    /// User that sent the message originally
    pub sender_user: User,
}

impl Default for MessageOriginUser {
    fn default() -> Self {
        Self {
            r#type: "user".to_owned(),
            date: Default::default(),
            sender_user: Default::default(),
        }
    }
}

/// `MessageReactionCountUpdated` — see the [official definition](https://core.telegram.org/bots/api#messagereactioncountupdated).
/// This object represents reaction changes on a message with anonymous reactions.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MessageReactionCountUpdated {
    /// The chat containing the message
    pub chat: Chat,
    /// Unique message identifier inside the chat
    pub message_id: i64,
    /// Date of the change in Unix time
    pub date: i64,
    /// List of reactions that are present on the message
    pub reactions: Vec<ReactionCount>,
}

/// `MessageReactionUpdated` — see the [official definition](https://core.telegram.org/bots/api#messagereactionupdated).
/// This object represents a change of a reaction on a message performed by a user.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MessageReactionUpdated {
    /// The chat containing the message the user reacted to
    pub chat: Chat,
    /// Unique identifier of the message inside the chat
    pub message_id: i64,
    /// Optional . The user that changed the reaction, if the user isn't anonymous
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// Optional . The chat on behalf of which the reaction was changed, if the user is anonymous
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor_chat: Option<Chat>,
    /// Date of the change in Unix time
    pub date: i64,
    /// Previous list of reaction types that were set by the user
    pub old_reaction: Vec<ReactionType>,
    /// New list of reaction types that have been set by the user
    pub new_reaction: Vec<ReactionType>,
}

/// `OrderInfo` — see the [official definition](https://core.telegram.org/bots/api#orderinfo).
/// This object represents information about an order.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OrderInfo {
    /// Optional . User name
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Optional . User's phone number
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Optional . User email
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Optional . User shipping address
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipping_address: Option<ShippingAddress>,
}

/// `OwnedGiftRegular` — see the [official definition](https://core.telegram.org/bots/api#ownedgiftregular).
/// Describes a regular gift owned by a user or a chat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OwnedGiftRegular {
    /// Type of the gift, always “regular”
    pub r#type: String,
    /// Information about the regular gift
    pub gift: Gift,
    /// Optional . Unique identifier of the gift for the bot; for gifts received on behalf of business
    /// accounts only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owned_gift_id: Option<String>,
    /// Optional . Sender of the gift if it is a known user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_user: Option<User>,
    /// Date the gift was sent in Unix time
    pub send_date: i64,
    /// Optional . Text of the message that was added to the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Optional . Special entities that appear in the text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<MessageEntity>>,
    /// Optional . True , if the sender and gift text are shown only to the gift receiver; otherwise,
    /// everyone will be able to see them
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_private: Option<bool>,
    /// Optional . True , if the gift is displayed on the account's profile page; for gifts received on
    /// behalf of business accounts only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_saved: Option<bool>,
    /// Optional . True , if the gift can be upgraded to a unique gift; for gifts received on behalf of
    /// business accounts only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_be_upgraded: Option<bool>,
    /// Optional . True , if the gift was refunded and isn't available anymore
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub was_refunded: Option<bool>,
    /// Optional . Number of Telegram Stars that can be claimed by the receiver instead of the gift;
    /// omitted if the gift cannot be converted to Telegram Stars; for gifts received on behalf of
    /// business accounts only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub convert_star_count: Option<i64>,
    /// Optional . Number of Telegram Stars that were paid for the ability to upgrade the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prepaid_upgrade_star_count: Option<i64>,
    /// Optional . True , if the gift's upgrade was purchased after the gift was sent; for gifts received
    /// on behalf of business accounts only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_upgrade_separate: Option<bool>,
    /// Optional . Unique number reserved for this gift when upgraded. See the number field in UniqueGift
    /// .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_gift_number: Option<i64>,
}

impl Default for OwnedGiftRegular {
    fn default() -> Self {
        Self {
            r#type: "regular".to_owned(),
            gift: Default::default(),
            owned_gift_id: None,
            sender_user: None,
            send_date: Default::default(),
            text: None,
            entities: None,
            is_private: None,
            is_saved: None,
            can_be_upgraded: None,
            was_refunded: None,
            convert_star_count: None,
            prepaid_upgrade_star_count: None,
            is_upgrade_separate: None,
            unique_gift_number: None,
        }
    }
}

/// `OwnedGiftUnique` — see the [official definition](https://core.telegram.org/bots/api#ownedgiftunique).
/// Describes a unique gift received and owned by a user or a chat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OwnedGiftUnique {
    /// Type of the gift, always “unique”
    pub r#type: String,
    /// Information about the unique gift
    pub gift: UniqueGift,
    /// Optional . Unique identifier of the received gift for the bot; for gifts received on behalf of
    /// business accounts only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owned_gift_id: Option<String>,
    /// Optional . Sender of the gift if it is a known user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_user: Option<User>,
    /// Date the gift was sent in Unix time
    pub send_date: i64,
    /// Optional . True , if the gift is displayed on the account's profile page; for gifts received on
    /// behalf of business accounts only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_saved: Option<bool>,
    /// Optional . True , if the gift can be transferred to another owner; for gifts received on behalf of
    /// business accounts only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_be_transferred: Option<bool>,
    /// Optional . Number of Telegram Stars that must be paid to transfer the gift; omitted if the bot
    /// cannot transfer the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transfer_star_count: Option<i64>,
    /// Optional . Point in time (Unix timestamp) when the gift can be transferred. If it is in the past,
    /// then the gift can be transferred now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_transfer_date: Option<i64>,
}

impl Default for OwnedGiftUnique {
    fn default() -> Self {
        Self {
            r#type: "unique".to_owned(),
            gift: Default::default(),
            owned_gift_id: None,
            sender_user: None,
            send_date: Default::default(),
            is_saved: None,
            can_be_transferred: None,
            transfer_star_count: None,
            next_transfer_date: None,
        }
    }
}

/// `OwnedGifts` — see the [official definition](https://core.telegram.org/bots/api#ownedgifts).
/// Contains the list of gifts received and owned by a user or a chat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OwnedGifts {
    /// The total number of gifts owned by the user or the chat
    pub total_count: i64,
    /// The list of gifts
    pub gifts: Vec<OwnedGift>,
    /// Optional . Offset for the next request. If empty, then there are no more results.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_offset: Option<String>,
}

/// `PaidMediaInfo` — see the [official definition](https://core.telegram.org/bots/api#paidmediainfo).
/// Describes the paid media added to a message.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaidMediaInfo {
    /// The number of Telegram Stars that must be paid to buy access to the media
    pub star_count: i64,
    /// Information about the paid media
    pub paid_media: Vec<PaidMedia>,
}

/// `PaidMediaLivePhoto` — see the [official definition](https://core.telegram.org/bots/api#paidmedialivephoto).
/// The paid media is a live photo .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PaidMediaLivePhoto {
    /// Type of the paid media, always “live_photo”
    pub r#type: String,
    /// The photo
    pub live_photo: LivePhoto,
}

impl Default for PaidMediaLivePhoto {
    fn default() -> Self {
        Self {
            r#type: "live_photo".to_owned(),
            live_photo: Default::default(),
        }
    }
}

/// `PaidMediaPhoto` — see the [official definition](https://core.telegram.org/bots/api#paidmediaphoto).
/// The paid media is a photo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PaidMediaPhoto {
    /// Type of the paid media, always “photo”
    pub r#type: String,
    /// The photo
    pub photo: Vec<PhotoSize>,
}

impl Default for PaidMediaPhoto {
    fn default() -> Self {
        Self {
            r#type: "photo".to_owned(),
            photo: Default::default(),
        }
    }
}

/// `PaidMediaPreview` — see the [official definition](https://core.telegram.org/bots/api#paidmediapreview).
/// The paid media isn't available before the payment.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PaidMediaPreview {
    /// Type of the paid media, always “preview”
    pub r#type: String,
    /// Optional . Media width as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// Optional . Media height as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// Optional . Duration of the media in seconds as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
}

impl Default for PaidMediaPreview {
    fn default() -> Self {
        Self {
            r#type: "preview".to_owned(),
            width: None,
            height: None,
            duration: None,
        }
    }
}

/// `PaidMediaPurchased` — see the [official definition](https://core.telegram.org/bots/api#paidmediapurchased).
/// This object contains information about a paid media purchase.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaidMediaPurchased {
    /// User who purchased the media
    pub from: User,
    /// Bot-specified paid media payload
    pub paid_media_payload: String,
}

/// `PaidMediaVideo` — see the [official definition](https://core.telegram.org/bots/api#paidmediavideo).
/// The paid media is a video.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PaidMediaVideo {
    /// Type of the paid media, always “video”
    pub r#type: String,
    /// The video
    pub video: Video,
}

impl Default for PaidMediaVideo {
    fn default() -> Self {
        Self {
            r#type: "video".to_owned(),
            video: Default::default(),
        }
    }
}

/// `PaidMessagePriceChanged` — see the [official definition](https://core.telegram.org/bots/api#paidmessagepricechanged).
/// Describes a service message about a change in the price of paid messages within a chat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaidMessagePriceChanged {
    /// The new number of Telegram Stars that must be paid by non-administrator users of the supergroup
    /// chat for each sent message
    pub paid_message_star_count: i64,
}

/// `PassportData` — see the [official definition](https://core.telegram.org/bots/api#passportdata).
/// Describes Telegram Passport data shared with the bot by the user.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PassportData {
    /// Array with information about documents and other Telegram Passport elements that was shared with
    /// the bot
    pub data: Vec<EncryptedPassportElement>,
    /// Encrypted credentials required to decrypt the data
    pub credentials: EncryptedCredentials,
}

/// `PassportElementErrorDataField` — see the [official definition](https://core.telegram.org/bots/api#passportelementerrordatafield).
/// Represents an issue in one of the data fields that was provided by the user. The error is
/// considered resolved when the field's value changes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorDataField {
    /// Error source, must be data
    pub source: String,
    /// The section of the user's Telegram Passport which has the error, one of “personal_details”,
    /// “passport”, “driver_license”, “identity_card”, “internal_passport”, “address”
    pub r#type: String,
    /// Name of the data field which has the error
    pub field_name: String,
    /// Base64-encoded data hash
    pub data_hash: String,
    /// Error message
    pub message: String,
}

impl Default for PassportElementErrorDataField {
    fn default() -> Self {
        Self {
            source: "data".to_owned(),
            r#type: Default::default(),
            field_name: Default::default(),
            data_hash: Default::default(),
            message: Default::default(),
        }
    }
}

/// `PassportElementErrorFile` — see the [official definition](https://core.telegram.org/bots/api#passportelementerrorfile).
/// Represents an issue with a document scan. The error is considered resolved when the file with the
/// document scan changes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorFile {
    /// Error source, must be file
    pub source: String,
    /// The section of the user's Telegram Passport which has the issue, one of “utility_bill”,
    /// “bank_statement”, “rental_agreement”, “passport_registration”, “temporary_registration”
    pub r#type: String,
    /// Base64-encoded file hash
    pub file_hash: String,
    /// Error message
    pub message: String,
}

impl Default for PassportElementErrorFile {
    fn default() -> Self {
        Self {
            source: "file".to_owned(),
            r#type: Default::default(),
            file_hash: Default::default(),
            message: Default::default(),
        }
    }
}

/// `PassportElementErrorFiles` — see the [official definition](https://core.telegram.org/bots/api#passportelementerrorfiles).
/// Represents an issue with a list of scans. The error is considered resolved when the list of files
/// containing the scans changes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorFiles {
    /// Error source, must be files
    pub source: String,
    /// The section of the user's Telegram Passport which has the issue, one of “utility_bill”,
    /// “bank_statement”, “rental_agreement”, “passport_registration”, “temporary_registration”
    pub r#type: String,
    /// List of base64-encoded file hashes
    pub file_hashes: Vec<String>,
    /// Error message
    pub message: String,
}

impl Default for PassportElementErrorFiles {
    fn default() -> Self {
        Self {
            source: "files".to_owned(),
            r#type: Default::default(),
            file_hashes: Default::default(),
            message: Default::default(),
        }
    }
}

/// `PassportElementErrorFrontSide` — see the [official definition](https://core.telegram.org/bots/api#passportelementerrorfrontside).
/// Represents an issue with the front side of a document. The error is considered resolved when the
/// file with the front side of the document changes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorFrontSide {
    /// Error source, must be front_side
    pub source: String,
    /// The section of the user's Telegram Passport which has the issue, one of “passport”,
    /// “driver_license”, “identity_card”, “internal_passport”
    pub r#type: String,
    /// Base64-encoded hash of the file with the front side of the document
    pub file_hash: String,
    /// Error message
    pub message: String,
}

impl Default for PassportElementErrorFrontSide {
    fn default() -> Self {
        Self {
            source: "front_side".to_owned(),
            r#type: Default::default(),
            file_hash: Default::default(),
            message: Default::default(),
        }
    }
}

/// `PassportElementErrorReverseSide` — see the [official definition](https://core.telegram.org/bots/api#passportelementerrorreverseside).
/// Represents an issue with the reverse side of a document. The error is considered resolved when the
/// file with reverse side of the document changes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorReverseSide {
    /// Error source, must be reverse_side
    pub source: String,
    /// The section of the user's Telegram Passport which has the issue, one of “driver_license”,
    /// “identity_card”
    pub r#type: String,
    /// Base64-encoded hash of the file with the reverse side of the document
    pub file_hash: String,
    /// Error message
    pub message: String,
}

impl Default for PassportElementErrorReverseSide {
    fn default() -> Self {
        Self {
            source: "reverse_side".to_owned(),
            r#type: Default::default(),
            file_hash: Default::default(),
            message: Default::default(),
        }
    }
}

/// `PassportElementErrorSelfie` — see the [official definition](https://core.telegram.org/bots/api#passportelementerrorselfie).
/// Represents an issue with the selfie with a document. The error is considered resolved when the
/// file with the selfie changes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorSelfie {
    /// Error source, must be selfie
    pub source: String,
    /// The section of the user's Telegram Passport which has the issue, one of “passport”,
    /// “driver_license”, “identity_card”, “internal_passport”
    pub r#type: String,
    /// Base64-encoded hash of the file with the selfie
    pub file_hash: String,
    /// Error message
    pub message: String,
}

impl Default for PassportElementErrorSelfie {
    fn default() -> Self {
        Self {
            source: "selfie".to_owned(),
            r#type: Default::default(),
            file_hash: Default::default(),
            message: Default::default(),
        }
    }
}

/// `PassportElementErrorTranslationFile` — see the [official definition](https://core.telegram.org/bots/api#passportelementerrortranslationfile).
/// Represents an issue with one of the files that constitute the translation of a document. The error
/// is considered resolved when the file changes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorTranslationFile {
    /// Error source, must be translation_file
    pub source: String,
    /// Type of element of the user's Telegram Passport which has the issue, one of “passport”,
    /// “driver_license”, “identity_card”, “internal_passport”, “utility_bill”, “bank_statement”,
    /// “rental_agreement”, “passport_registration”, “temporary_registration”
    pub r#type: String,
    /// Base64-encoded file hash
    pub file_hash: String,
    /// Error message
    pub message: String,
}

impl Default for PassportElementErrorTranslationFile {
    fn default() -> Self {
        Self {
            source: "translation_file".to_owned(),
            r#type: Default::default(),
            file_hash: Default::default(),
            message: Default::default(),
        }
    }
}

/// `PassportElementErrorTranslationFiles` — see the [official definition](https://core.telegram.org/bots/api#passportelementerrortranslationfiles).
/// Represents an issue with the translated version of a document. The error is considered resolved
/// when a file with the document translation change.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorTranslationFiles {
    /// Error source, must be translation_files
    pub source: String,
    /// Type of element of the user's Telegram Passport which has the issue, one of “passport”,
    /// “driver_license”, “identity_card”, “internal_passport”, “utility_bill”, “bank_statement”,
    /// “rental_agreement”, “passport_registration”, “temporary_registration”
    pub r#type: String,
    /// List of base64-encoded file hashes
    pub file_hashes: Vec<String>,
    /// Error message
    pub message: String,
}

impl Default for PassportElementErrorTranslationFiles {
    fn default() -> Self {
        Self {
            source: "translation_files".to_owned(),
            r#type: Default::default(),
            file_hashes: Default::default(),
            message: Default::default(),
        }
    }
}

/// `PassportElementErrorUnspecified` — see the [official definition](https://core.telegram.org/bots/api#passportelementerrorunspecified).
/// Represents an issue in an unspecified place. The error is considered resolved when new data is
/// added.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorUnspecified {
    /// Error source, must be unspecified
    pub source: String,
    /// Type of element of the user's Telegram Passport which has the issue
    pub r#type: String,
    /// Base64-encoded element hash
    pub element_hash: String,
    /// Error message
    pub message: String,
}

impl Default for PassportElementErrorUnspecified {
    fn default() -> Self {
        Self {
            source: "unspecified".to_owned(),
            r#type: Default::default(),
            element_hash: Default::default(),
            message: Default::default(),
        }
    }
}

/// `PassportFile` — see the [official definition](https://core.telegram.org/bots/api#passportfile).
/// This object represents a file uploaded to Telegram Passport. Currently all Telegram Passport files
/// are in JPEG format when decrypted and don't exceed 10MB.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PassportFile {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different
    /// bots. Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// File size in bytes
    pub file_size: i64,
    /// Unix time when the file was uploaded
    pub file_date: i64,
}

/// `PhotoSize` — see the [official definition](https://core.telegram.org/bots/api#photosize).
/// This object represents one size of a photo or a file / sticker thumbnail.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PhotoSize {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different
    /// bots. Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Photo width
    pub width: i64,
    /// Photo height
    pub height: i64,
    /// Optional . File size in bytes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}

/// `Poll` — see the [official definition](https://core.telegram.org/bots/api#poll).
/// This object contains information about a poll.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Poll {
    /// Unique poll identifier
    pub id: String,
    /// Poll question, 1-300 characters
    pub question: String,
    /// Optional . Special entities that appear in the question . Currently, only custom emoji entities
    /// are allowed in poll questions
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question_entities: Option<Vec<MessageEntity>>,
    /// List of poll options
    pub options: Vec<PollOption>,
    /// Total number of users that voted in the poll
    pub total_voter_count: i64,
    /// True , if the poll is closed
    pub is_closed: bool,
    /// True , if the poll is anonymous
    pub is_anonymous: bool,
    /// Poll type, currently can be “regular” or “quiz”
    pub r#type: String,
    /// True , if the poll allows multiple answers
    pub allows_multiple_answers: bool,
    /// True , if the poll allows to change the chosen answer options
    pub allows_revoting: bool,
    /// True if voting is limited to users who have been members of the chat where the poll was originally
    /// sent for more than 24 hours
    pub members_only: bool,
    /// Optional . A list of two-letter ISO 3166-1 alpha-2 country codes indicating the countries from
    /// which users can vote in the poll. The country code “FT” is used for users with anonymous numbers.
    /// If omitted, then users from any country can participate in the poll.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country_codes: Option<Vec<String>>,
    /// Optional . Array of 0-based identifiers of the correct answer options. Available only for polls in
    /// quiz mode which are closed or were sent (not forwarded) by the bot or to the private chat with the
    /// bot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correct_option_ids: Option<Vec<i64>>,
    /// Optional . Text that is shown when a user chooses an incorrect answer or taps on the lamp icon in
    /// a quiz-style poll, 0-200 characters
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explanation: Option<String>,
    /// Optional . Special entities like usernames, URLs, bot commands, etc. that appear in the
    /// explanation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explanation_entities: Option<Vec<MessageEntity>>,
    /// Optional . Media added to the quiz explanation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explanation_media: Option<PollMedia>,
    /// Optional . Amount of time in seconds the poll will be active after creation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_period: Option<i64>,
    /// Optional . Point in time (Unix timestamp) when the poll will be automatically closed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub close_date: Option<i64>,
    /// Optional . Description of the poll; for polls inside the Message object only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional . Special entities like usernames, URLs, bot commands, etc. that appear in the
    /// description
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description_entities: Option<Vec<MessageEntity>>,
    /// Optional . Media added to the poll description; for polls inside the Message object only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<PollMedia>,
}

/// `PollAnswer` — see the [official definition](https://core.telegram.org/bots/api#pollanswer).
/// This object represents an answer of a user in a non-anonymous poll.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PollAnswer {
    /// Unique poll identifier
    pub poll_id: String,
    /// Optional . The chat that changed the answer to the poll, if the voter is anonymous
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voter_chat: Option<Chat>,
    /// Optional . The user that changed the answer to the poll, if the voter isn't anonymous
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// 0-based identifiers of chosen answer options. May be empty if the vote was retracted.
    pub option_ids: Vec<i64>,
    /// Persistent identifiers of the chosen answer options. May be empty if the vote was retracted.
    pub option_persistent_ids: Vec<String>,
}

/// `PollMedia` — see the [official definition](https://core.telegram.org/bots/api#pollmedia).
/// At most one of the optional fields can be present in any given object.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PollMedia {
    /// Optional . Media is an animation, information about the animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<Animation>,
    /// Optional . Media is an audio file, information about the file; currently, can't be received in a
    /// poll option
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<Audio>,
    /// Optional . Media is a general file, information about the file; currently, can't be received in a
    /// poll option
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<Document>,
    /// Optional . The HTTP link attached to the poll option
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<Link>,
    /// Optional . Media is a live photo, information about the live photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_photo: Option<LivePhoto>,
    /// Optional . Media is a shared location, information about the location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
    /// Optional . Media is a photo, available sizes of the photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<Vec<PhotoSize>>,
    /// Optional . Media is a sticker, information about the sticker; currently, for poll options only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sticker: Option<Sticker>,
    /// Optional . Media is a venue, information about the venue
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub venue: Option<Venue>,
    /// Optional . Media is a video, information about the video
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<Video>,
}

/// `PollOption` — see the [official definition](https://core.telegram.org/bots/api#polloption).
/// This object contains information about one answer option in a poll.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PollOption {
    /// Unique identifier of the option, persistent on option addition and deletion
    pub persistent_id: String,
    /// Option text, 1-100 characters
    pub text: String,
    /// Optional . Special entities that appear in the option text . Currently, only custom emoji entities
    /// are allowed in poll option texts
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_entities: Option<Vec<MessageEntity>>,
    /// Optional . Media added to the poll option
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<PollMedia>,
    /// Number of users who voted for this option; may be 0 if unknown
    pub voter_count: i64,
    /// Optional . User who added the option; omitted if the option wasn't added by a user after poll
    /// creation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_by_user: Option<User>,
    /// Optional . Chat that added the option; omitted if the option wasn't added by a chat after poll
    /// creation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_by_chat: Option<Chat>,
    /// Optional . Point in time (Unix timestamp) when the option was added; omitted if the option existed
    /// in the original poll
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub addition_date: Option<i64>,
}

/// `PollOptionAdded` — see the [official definition](https://core.telegram.org/bots/api#polloptionadded).
/// Describes a service message about an option added to a poll.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PollOptionAdded {
    /// Optional . Message containing the poll to which the option was added, if known. Note that the
    /// Message object in this field will not contain the reply_to_message field even if it itself is a
    /// reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_message: Option<Box<MaybeInaccessibleMessage>>,
    /// Unique identifier of the added option
    pub option_persistent_id: String,
    /// Option text
    pub option_text: String,
    /// Optional . Special entities that appear in the option_text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option_text_entities: Option<Vec<MessageEntity>>,
}

/// `PollOptionDeleted` — see the [official definition](https://core.telegram.org/bots/api#polloptiondeleted).
/// Describes a service message about an option deleted from a poll.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PollOptionDeleted {
    /// Optional . Message containing the poll from which the option was deleted, if known. Note that the
    /// Message object in this field will not contain the reply_to_message field even if it itself is a
    /// reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_message: Option<Box<MaybeInaccessibleMessage>>,
    /// Unique identifier of the deleted option
    pub option_persistent_id: String,
    /// Option text
    pub option_text: String,
    /// Optional . Special entities that appear in the option_text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option_text_entities: Option<Vec<MessageEntity>>,
}

/// `PreCheckoutQuery` — see the [official definition](https://core.telegram.org/bots/api#precheckoutquery).
/// This object contains information about an incoming pre-checkout query.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PreCheckoutQuery {
    /// Unique query identifier
    pub id: String,
    /// User who sent the query
    pub from: User,
    /// Three-letter ISO 4217 currency code, or “XTR” for payments in Telegram Stars
    pub currency: String,
    /// Total price in the smallest units of the currency (integer, not float/double). For example, for a
    /// price of US$ 1.45 pass amount = 145 . See the exp parameter in currencies.json , it shows the
    /// number of digits past the decimal point for each currency (2 for the majority of currencies).
    pub total_amount: i64,
    /// Bot-specified invoice payload
    pub invoice_payload: String,
    /// Optional . Identifier of the shipping option chosen by the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipping_option_id: Option<String>,
    /// Optional . Order information provided by the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_info: Option<OrderInfo>,
}

/// `PreparedInlineMessage` — see the [official definition](https://core.telegram.org/bots/api#preparedinlinemessage).
/// Describes an inline message to be sent by a user of a Mini App.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PreparedInlineMessage {
    /// Unique identifier of the prepared message
    pub id: String,
    /// Expiration date of the prepared message, in Unix time. Expired prepared messages can no longer be
    /// used.
    pub expiration_date: i64,
}

/// `PreparedKeyboardButton` — see the [official definition](https://core.telegram.org/bots/api#preparedkeyboardbutton).
/// Describes a keyboard button to be used by a user of a Mini App.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PreparedKeyboardButton {
    /// Unique identifier of the keyboard button
    pub id: String,
}

/// `ProximityAlertTriggered` — see the [official definition](https://core.telegram.org/bots/api#proximityalerttriggered).
/// This object represents the content of a service message, sent whenever a user in the chat triggers
/// a proximity alert set by another user.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ProximityAlertTriggered {
    /// User that triggered the alert
    pub traveler: User,
    /// User that set the alert
    pub watcher: User,
    /// The distance between the users
    pub distance: i64,
}

/// `ReactionCount` — see the [official definition](https://core.telegram.org/bots/api#reactioncount).
/// Represents a reaction added to a message along with the number of times it was added.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReactionCount {
    /// Type of the reaction
    pub r#type: ReactionType,
    /// Number of times the reaction was added
    pub total_count: i64,
}

/// `ReactionTypeCustomEmoji` — see the [official definition](https://core.telegram.org/bots/api#reactiontypecustomemoji).
/// The reaction is based on a custom emoji.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReactionTypeCustomEmoji {
    /// Type of the reaction, always “custom_emoji”
    pub r#type: String,
    /// Custom emoji identifier
    pub custom_emoji_id: String,
}

impl Default for ReactionTypeCustomEmoji {
    fn default() -> Self {
        Self {
            r#type: "custom_emoji".to_owned(),
            custom_emoji_id: Default::default(),
        }
    }
}

/// `ReactionTypeEmoji` — see the [official definition](https://core.telegram.org/bots/api#reactiontypeemoji).
/// The reaction is based on an emoji.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReactionTypeEmoji {
    /// Type of the reaction, always “emoji”
    pub r#type: String,
    /// Reaction emoji. Currently, it can be one of " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ",
    /// " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", "
    /// ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ",
    /// " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", "
    /// ", " ", " ", " ".
    pub emoji: String,
}

impl Default for ReactionTypeEmoji {
    fn default() -> Self {
        Self {
            r#type: "emoji".to_owned(),
            emoji: Default::default(),
        }
    }
}

/// `ReactionTypePaid` — see the [official definition](https://core.telegram.org/bots/api#reactiontypepaid).
/// The reaction is paid.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReactionTypePaid {
    /// Type of the reaction, always “paid”
    pub r#type: String,
}

impl Default for ReactionTypePaid {
    fn default() -> Self {
        Self {
            r#type: "paid".to_owned(),
        }
    }
}

/// `RefundedPayment` — see the [official definition](https://core.telegram.org/bots/api#refundedpayment).
/// This object contains basic information about a refunded payment.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RefundedPayment {
    /// Three-letter ISO 4217 currency code, or “XTR” for payments in Telegram Stars . Currently, always
    /// “XTR”.
    pub currency: String,
    /// Total refunded price in the smallest units of the currency (integer, not float/double). For
    /// example, for a price of US$ 1.45 , total_amount = 145 . See the exp parameter in currencies.json ,
    /// it shows the number of digits past the decimal point for each currency (2 for the majority of
    /// currencies).
    pub total_amount: i64,
    /// Bot-specified invoice payload
    pub invoice_payload: String,
    /// Telegram payment identifier
    pub telegram_payment_charge_id: String,
    /// Optional . Provider payment identifier
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_payment_charge_id: Option<String>,
}

/// `ReplyKeyboardMarkup` — see the [official definition](https://core.telegram.org/bots/api#replykeyboardmarkup).
/// This object represents a custom keyboard with reply options (see Introduction to bots for details
/// and examples). Not supported in channels and for messages sent on behalf of a business account.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ReplyKeyboardMarkup {
    /// Array of button rows, each represented by an Array of KeyboardButton objects
    pub keyboard: Vec<Vec<KeyboardButton>>,
    /// Optional . Requests clients to always show the keyboard when the regular keyboard is hidden.
    /// Defaults to False , in which case the custom keyboard can be hidden and opened with a keyboard
    /// icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_persistent: Option<bool>,
    /// Optional . Requests clients to resize the keyboard vertically for optimal fit (e.g., make the
    /// keyboard smaller if there are just two rows of buttons). Defaults to False , in which case the
    /// custom keyboard is always of the same height as the app's standard keyboard.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resize_keyboard: Option<bool>,
    /// Optional . Requests clients to hide the keyboard as soon as it's been used. The keyboard will
    /// still be available, but clients will automatically display the usual letter-keyboard in the chat -
    /// the user can press a special button in the input field to see the custom keyboard again. Defaults
    /// to False .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub one_time_keyboard: Option<bool>,
    /// Optional . The placeholder to be shown in the input field when the keyboard is active; 1-64
    /// characters
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_field_placeholder: Option<String>,
    /// Optional . Use this parameter if you want to show the keyboard to specific users only. Targets: 1)
    /// users that are @mentioned in the text of the Message object; 2) if the bot's message is a reply to
    /// a message in the same chat and forum topic, sender of the original message. Example: A user
    /// requests to change the bot's language, bot replies to the request with a keyboard to select the
    /// new language. Other users in the group don't see the keyboard.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selective: Option<bool>,
    /// Optional . Pass True if the reply interface must be shown to the user, as if they had manually
    /// selected the bot's message and tapped 'Reply'
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub force_reply: Option<bool>,
}

/// `ReplyKeyboardRemove` — see the [official definition](https://core.telegram.org/bots/api#replykeyboardremove).
/// Upon receiving a message with this object, Telegram clients will remove the current custom
/// keyboard and display the default letter-keyboard. By default, custom keyboards are displayed until
/// a new keyboard is sent by a bot. An exception is made for one-time keyboards that are hidden
/// immediately after the user presses a button (see ReplyKeyboardMarkup ). Not supported in channels
/// and for messages sent on behalf of a business account.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ReplyKeyboardRemove {
    /// Requests clients to remove the custom keyboard (user will not be able to summon this keyboard; if
    /// you want to hide the keyboard from sight but keep it accessible, use one_time_keyboard in
    /// ReplyKeyboardMarkup )
    pub remove_keyboard: bool,
    /// Optional . Use this parameter if you want to remove the keyboard for specific users only. Targets:
    /// 1\) users that are @mentioned in the text of the Message object; 2) if the bot's message is a
    /// reply to a message in the same chat and forum topic, sender of the original message. Example: A
    /// user votes in a poll, bot returns confirmation message in reply to the vote and removes the
    /// keyboard for that user, while still showing the keyboard with poll options to users who haven't
    /// voted yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selective: Option<bool>,
}

/// `ReplyParameters` — see the [official definition](https://core.telegram.org/bots/api#replyparameters).
/// Describes reply parameters for the message that is being sent.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ReplyParameters {
    /// Optional . Identifier of the message that will be replied to in the current chat, or in the chat
    /// chat_id if it is specified. Required if ephemeral_message_id isn't specified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_id: Option<i64>,
    /// Optional . If the message to be replied to is from a different chat, unique identifier for the
    /// chat or username of the bot, supergroup or channel in the format @username . Not supported for
    /// messages sent on behalf of a business account, messages from channel direct messages chats and
    /// ephemeral messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_id: Option<crate::chat_id::ChatId>,
    /// Optional . Identifier of the incoming ephemeral message that will be replied to in the current
    /// chat. A reply to an ephemeral message must itself be an ephemeral message. An ephemeral message
    /// may only be replied to within 15 seconds of being sent. Required if message_id isn't specified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_id: Option<i64>,
    /// Optional . Pass True if the message should be sent even if the specified message to be replied to
    /// is not found. Always False for replies in another chat or forum topic, and sent ephemeral
    /// messages. Always True for messages sent on behalf of a business account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_sending_without_reply: Option<bool>,
    /// Optional . Quoted part of the message to be replied to; 0-1024 characters after entities parsing.
    /// The quote must be an exact substring of the message to be replied to, including bold , italic ,
    /// underline , strikethrough , spoiler , custom_emoji , and date_time entities. The message will fail
    /// to send if the quote isn't found in the original message. Ignored for ephemeral messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
    /// Optional . Mode for parsing entities in the quote. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote_parse_mode: Option<String>,
    /// Optional . A JSON-serialized list of special entities that appear in the quote. It can be
    /// specified instead of quote_parse_mode .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote_entities: Option<Vec<MessageEntity>>,
    /// Optional . Position of the quote in the original message in UTF-16 code units
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote_position: Option<i64>,
    /// Optional . Identifier of the specific checklist task to be replied to
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_task_id: Option<i64>,
    /// Optional . Persistent identifier of the specific poll option to be replied to
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_option_id: Option<String>,
}

/// `ResponseParameters` — see the [official definition](https://core.telegram.org/bots/api#responseparameters).
/// Describes why a request was unsuccessful.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ResponseParameters {
    /// Optional . The group has been migrated to a supergroup with the specified identifier. This number
    /// may have more than 32 significant bits and some programming languages may have difficulty/silent
    /// defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or
    /// double-precision float type are safe for storing this identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub migrate_to_chat_id: Option<i64>,
    /// Optional . In case of exceeding flood control, the number of seconds left to wait before the
    /// request can be repeated
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_after: Option<i64>,
}

/// `RevenueWithdrawalStateFailed` — see the [official definition](https://core.telegram.org/bots/api#revenuewithdrawalstatefailed).
/// The withdrawal failed and the transaction was refunded.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RevenueWithdrawalStateFailed {
    /// Type of the state, always “failed”
    pub r#type: String,
}

impl Default for RevenueWithdrawalStateFailed {
    fn default() -> Self {
        Self {
            r#type: "failed".to_owned(),
        }
    }
}

/// `RevenueWithdrawalStatePending` — see the [official definition](https://core.telegram.org/bots/api#revenuewithdrawalstatepending).
/// The withdrawal is in progress.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RevenueWithdrawalStatePending {
    /// Type of the state, always “pending”
    pub r#type: String,
}

impl Default for RevenueWithdrawalStatePending {
    fn default() -> Self {
        Self {
            r#type: "pending".to_owned(),
        }
    }
}

/// `RevenueWithdrawalStateSucceeded` — see the [official definition](https://core.telegram.org/bots/api#revenuewithdrawalstatesucceeded).
/// The withdrawal succeeded.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RevenueWithdrawalStateSucceeded {
    /// Type of the state, always “succeeded”
    pub r#type: String,
    /// Date the withdrawal was completed in Unix time
    pub date: i64,
    /// An HTTPS URL that can be used to see transaction details
    pub url: String,
}

impl Default for RevenueWithdrawalStateSucceeded {
    fn default() -> Self {
        Self {
            r#type: "succeeded".to_owned(),
            date: Default::default(),
            url: Default::default(),
        }
    }
}

/// `RichBlockAnchor` — see the [official definition](https://core.telegram.org/bots/api#richblockanchor).
/// A block with an anchor, corresponding to the HTML tag <a> with the attribute name .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockAnchor {
    /// Type of the block, always “anchor”
    pub r#type: String,
    /// The name of the anchor
    pub name: String,
}

impl Default for RichBlockAnchor {
    fn default() -> Self {
        Self {
            r#type: "anchor".to_owned(),
            name: Default::default(),
        }
    }
}

/// `RichBlockAnimation` — see the [official definition](https://core.telegram.org/bots/api#richblockanimation).
/// A block with an animation, corresponding to the HTML tag <video> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockAnimation {
    /// Type of the block, always “animation”
    pub r#type: String,
    /// The animation
    pub animation: Animation,
    /// Optional . True , if the media preview is covered by a spoiler animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
    /// Optional . Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl Default for RichBlockAnimation {
    fn default() -> Self {
        Self {
            r#type: "animation".to_owned(),
            animation: Default::default(),
            has_spoiler: None,
            caption: None,
        }
    }
}

/// `RichBlockAudio` — see the [official definition](https://core.telegram.org/bots/api#richblockaudio).
/// A block with a music file, corresponding to the HTML tag <audio> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockAudio {
    /// Type of the block, always “audio”
    pub r#type: String,
    /// The audio
    pub audio: Audio,
    /// Optional . Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl Default for RichBlockAudio {
    fn default() -> Self {
        Self {
            r#type: "audio".to_owned(),
            audio: Default::default(),
            caption: None,
        }
    }
}

/// `RichBlockBlockQuotation` — see the [official definition](https://core.telegram.org/bots/api#richblockblockquotation).
/// A block quotation, corresponding to the HTML tag <blockquote> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockBlockQuotation {
    /// Type of the block, always “blockquote”
    pub r#type: String,
    /// Content of the block
    pub blocks: Vec<RichBlock>,
    /// Optional . Credit of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

impl Default for RichBlockBlockQuotation {
    fn default() -> Self {
        Self {
            r#type: "blockquote".to_owned(),
            blocks: Default::default(),
            credit: None,
        }
    }
}

/// `RichBlockButtons` — see the [official definition](https://core.telegram.org/bots/api#richblockbuttons).
/// A block containing a list of buttons that are shown in one row, corresponding to the custom HTML
/// tag <tg-button-row> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockButtons {
    /// Type of the block, always “buttons”
    pub r#type: String,
    /// The buttons
    pub buttons: Vec<RichMessageButton>,
    /// Optional . Horizontal alignment of the buttons. Currently, must be one of “left”, “center”, or
    /// “right”.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<String>,
}

impl Default for RichBlockButtons {
    fn default() -> Self {
        Self {
            r#type: "buttons".to_owned(),
            buttons: Default::default(),
            align: None,
        }
    }
}

/// `RichBlockCaption` — see the [official definition](https://core.telegram.org/bots/api#richblockcaption).
/// Caption of a rich formatted block.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockCaption {
    /// Block caption
    pub text: RichText,
    /// Optional . Block credit which corresponds to the HTML tag <cite>
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

/// `RichBlockCollage` — see the [official definition](https://core.telegram.org/bots/api#richblockcollage).
/// A collage, corresponding to the custom HTML tag <tg-collage> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockCollage {
    /// Type of the block, always “collage”
    pub r#type: String,
    /// Elements of the collage
    pub blocks: Vec<RichBlock>,
    /// Optional . Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl Default for RichBlockCollage {
    fn default() -> Self {
        Self {
            r#type: "collage".to_owned(),
            blocks: Default::default(),
            caption: None,
        }
    }
}

/// `RichBlockDetails` — see the [official definition](https://core.telegram.org/bots/api#richblockdetails).
/// An expandable block for details disclosure, corresponding to the HTML tag <details> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockDetails {
    /// Type of the block, always “details”
    pub r#type: String,
    /// Always shown summary of the block
    pub summary: RichText,
    /// Content of the block
    pub blocks: Vec<RichBlock>,
    /// Optional . True , if the content of the block is visible by default
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_open: Option<bool>,
}

/// `RichBlockDivider` — see the [official definition](https://core.telegram.org/bots/api#richblockdivider).
/// A divider, corresponding to the HTML tag <hr/> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockDivider {
    /// Type of the block, always “divider”
    pub r#type: String,
}

impl Default for RichBlockDivider {
    fn default() -> Self {
        Self {
            r#type: "divider".to_owned(),
        }
    }
}

/// `RichBlockDocument` — see the [official definition](https://core.telegram.org/bots/api#richblockdocument).
/// A block with a general file, corresponding to the custom HTML tag <tg-document> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockDocument {
    /// Type of the block, always “document”
    pub r#type: String,
    /// The document
    pub document: Document,
    /// Optional . Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl Default for RichBlockDocument {
    fn default() -> Self {
        Self {
            r#type: "document".to_owned(),
            document: Default::default(),
            caption: None,
        }
    }
}

/// `RichBlockExpandableBlockQuotation` — see the [official definition](https://core.telegram.org/bots/api#richblockexpandableblockquotation).
/// A block quotation, corresponding to the HTML tag <blockquote> with custom attribute "expandable" .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockExpandableBlockQuotation {
    /// Type of the block, always “expandable_blockquote”
    pub r#type: String,
    /// Content of the block
    pub text: RichText,
    /// Optional . Credit of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

/// `RichBlockFooter` — see the [official definition](https://core.telegram.org/bots/api#richblockfooter).
/// A footer, corresponding to the HTML tag <footer> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockFooter {
    /// Type of the block, always “footer”
    pub r#type: String,
    /// Text of the block
    pub text: RichText,
}

/// `RichBlockList` — see the [official definition](https://core.telegram.org/bots/api#richblocklist).
/// A list of blocks, corresponding to the HTML tag <ul> or <ol> with multiple nested tags <li> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockList {
    /// Type of the block, always “list”
    pub r#type: String,
    /// Items of the list
    pub items: Vec<RichBlockListItem>,
}

impl Default for RichBlockList {
    fn default() -> Self {
        Self {
            r#type: "list".to_owned(),
            items: Default::default(),
        }
    }
}

/// `RichBlockListItem` — see the [official definition](https://core.telegram.org/bots/api#richblocklistitem).
/// An item of a list.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RichBlockListItem {
    /// Label of the item
    pub label: String,
    /// The content of the item
    pub blocks: Vec<RichBlock>,
    /// Optional . True , if the item has a checkbox
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_checkbox: Option<bool>,
    /// Optional . True , if the item has a checked checkbox
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_checked: Option<bool>,
    /// Optional . For ordered lists, the numeric value of the item label
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<i64>,
    /// Optional . For ordered lists, the type of the item label; must be one of “a” for lowercase
    /// letters, “A” for uppercase letters, “i” for lowercase Roman numerals, “I” for uppercase Roman
    /// numerals, or “1” for decimal numbers
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}

/// `RichBlockMap` — see the [official definition](https://core.telegram.org/bots/api#richblockmap).
/// A block with a map, corresponding to the custom HTML tag <tg-map> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockMap {
    /// Type of the block, always “map”
    pub r#type: String,
    /// Location of the center of the map
    pub location: Location,
    /// Map zoom level
    pub zoom: i64,
    /// Expected width of the map
    pub width: i64,
    /// Expected height of the map
    pub height: i64,
    /// Optional . Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl Default for RichBlockMap {
    fn default() -> Self {
        Self {
            r#type: "map".to_owned(),
            location: Default::default(),
            zoom: Default::default(),
            width: Default::default(),
            height: Default::default(),
            caption: None,
        }
    }
}

/// `RichBlockMathematicalExpression` — see the [official definition](https://core.telegram.org/bots/api#richblockmathematicalexpression).
/// A block with a mathematical expression in LaTeX format, corresponding to the custom HTML tag
/// <tg-math-block> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockMathematicalExpression {
    /// Type of the block, always “mathematical_expression”
    pub r#type: String,
    /// The mathematical expression in LaTeX format
    pub expression: String,
}

impl Default for RichBlockMathematicalExpression {
    fn default() -> Self {
        Self {
            r#type: "mathematical_expression".to_owned(),
            expression: Default::default(),
        }
    }
}

/// `RichBlockParagraph` — see the [official definition](https://core.telegram.org/bots/api#richblockparagraph).
/// A text paragraph, corresponding to the HTML tag <p> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockParagraph {
    /// Type of the block, always “paragraph”
    pub r#type: String,
    /// Text of the block
    pub text: RichText,
}

/// `RichBlockPhoto` — see the [official definition](https://core.telegram.org/bots/api#richblockphoto).
/// A block with a photo, corresponding to the HTML tag <img> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockPhoto {
    /// Type of the block, always “photo”
    pub r#type: String,
    /// Available sizes of the photo
    pub photo: Vec<PhotoSize>,
    /// Optional . True , if the media preview is covered by a spoiler animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
    /// Optional . Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl Default for RichBlockPhoto {
    fn default() -> Self {
        Self {
            r#type: "photo".to_owned(),
            photo: Default::default(),
            has_spoiler: None,
            caption: None,
        }
    }
}

/// `RichBlockPreformatted` — see the [official definition](https://core.telegram.org/bots/api#richblockpreformatted).
/// A preformatted text block, corresponding to the nested HTML tags <pre> and <code> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockPreformatted {
    /// Type of the block, always “pre”
    pub r#type: String,
    /// Text of the block
    pub text: RichText,
    /// Optional . The programming language of the text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

/// `RichBlockPullQuotation` — see the [official definition](https://core.telegram.org/bots/api#richblockpullquotation).
/// A quotation with centered text, loosely corresponding to the HTML tag <aside> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockPullQuotation {
    /// Type of the block, always “pullquote”
    pub r#type: String,
    /// Text of the block
    pub text: RichText,
    /// Optional . Credit of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

/// `RichBlockSectionHeading` — see the [official definition](https://core.telegram.org/bots/api#richblocksectionheading).
/// A section heading, corresponding to the HTML tags <h1> , <h2> , <h3> , <h4> , <h5> , or <h6> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockSectionHeading {
    /// Type of the block, always “heading”
    pub r#type: String,
    /// Text of the block
    pub text: RichText,
    /// Relative size of the text font; 1-6, 1 is the largest, 6 is the smallest
    pub size: i64,
}

/// `RichBlockSlideshow` — see the [official definition](https://core.telegram.org/bots/api#richblockslideshow).
/// A slideshow, corresponding to the custom HTML tag <tg-slideshow> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockSlideshow {
    /// Type of the block, always “slideshow”
    pub r#type: String,
    /// Elements of the slideshow
    pub blocks: Vec<RichBlock>,
    /// Optional . Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl Default for RichBlockSlideshow {
    fn default() -> Self {
        Self {
            r#type: "slideshow".to_owned(),
            blocks: Default::default(),
            caption: None,
        }
    }
}

/// `RichBlockTable` — see the [official definition](https://core.telegram.org/bots/api#richblocktable).
/// A table, corresponding to the HTML tag <table> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockTable {
    /// Type of the block, always “table”
    pub r#type: String,
    /// Cells of the table
    pub cells: Vec<Vec<RichBlockTableCell>>,
    /// Optional . True , if the table has borders
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_bordered: Option<bool>,
    /// Optional . True , if the table is striped
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_striped: Option<bool>,
    /// Optional . True , if table cells have smaller indents
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_compact: Option<bool>,
    /// Optional . Caption of the table
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichText>,
}

impl Default for RichBlockTable {
    fn default() -> Self {
        Self {
            r#type: "table".to_owned(),
            cells: Default::default(),
            is_bordered: None,
            is_striped: None,
            is_compact: None,
            caption: None,
        }
    }
}

/// `RichBlockTableCell` — see the [official definition](https://core.telegram.org/bots/api#richblocktablecell).
/// Cell in a table.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RichBlockTableCell {
    /// Optional . Text in the cell. If omitted, then the cell is invisible.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<RichText>,
    /// Optional . True , if the cell is a header cell
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_header: Option<bool>,
    /// Optional . The number of columns the cell spans if it is bigger than 1
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colspan: Option<i64>,
    /// Optional . The number of rows the cell spans if it is bigger than 1
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rowspan: Option<i64>,
    /// Horizontal cell content alignment. Currently, must be one of “left”, “center”, or “right”.
    pub align: String,
    /// Vertical cell content alignment. Currently, must be one of “top”, “middle”, or “bottom”.
    pub valign: String,
}

/// `RichBlockThinking` — see the [official definition](https://core.telegram.org/bots/api#richblockthinking).
/// A block with a “Thinking…” placeholder, corresponding to the custom HTML tag <tg-thinking> . The
/// block may be used only in sendRichMessageDraft , therefore it can't be received in messages. See
/// https://t.me/addemoji/AIActions for examples of custom emoji that are recommended for usage in the
/// block.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockThinking {
    /// Type of the block, always “thinking”
    pub r#type: String,
    /// Text of the block. See https://t.me/addemoji/AIActions for examples of custom emoji that are
    /// recommended for usage in the block.
    pub text: RichText,
}

/// `RichBlockVideo` — see the [official definition](https://core.telegram.org/bots/api#richblockvideo).
/// A block with a video, corresponding to the HTML tag <video> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockVideo {
    /// Type of the block, always “video”
    pub r#type: String,
    /// The video
    pub video: Video,
    /// Optional . True , if the media preview is covered by a spoiler animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
    /// Optional . Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl Default for RichBlockVideo {
    fn default() -> Self {
        Self {
            r#type: "video".to_owned(),
            video: Default::default(),
            has_spoiler: None,
            caption: None,
        }
    }
}

/// `RichBlockVoiceNote` — see the [official definition](https://core.telegram.org/bots/api#richblockvoicenote).
/// A block with a voice note, corresponding to the HTML tag <audio> .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockVoiceNote {
    /// Type of the block, always “voice_note”
    pub r#type: String,
    /// The voice note
    pub voice_note: Voice,
    /// Optional . Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl Default for RichBlockVoiceNote {
    fn default() -> Self {
        Self {
            r#type: "voice_note".to_owned(),
            voice_note: Default::default(),
            caption: None,
        }
    }
}

/// `RichMessage` — see the [official definition](https://core.telegram.org/bots/api#richmessage).
/// Rich formatted message.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RichMessage {
    /// Content of the message
    pub blocks: Vec<RichBlock>,
    /// Optional . True , if the rich message must be shown right-to-left
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_rtl: Option<bool>,
}

/// `RichMessageButton` — see the [official definition](https://core.telegram.org/bots/api#richmessagebutton).
/// This object represents a button in a RichMessage . Exactly one of the fields other than text and
/// style must be used to specify the type of the button.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichMessageButton {
    /// Text of the button. May contain only plain text, RichTextCustomEmoji and RichTextDateTime
    /// entities.
    pub text: Box<RichText>,
    /// Optional . Style of the button. Must be one of “danger”, “success”, “primary”, or “link” (the
    /// button is shown as a regular link without borders). Apps may use theme-specific colors for the
    /// button background and text based on the style. The style “link” is allowed only for callback
    /// buttons.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// Optional . HTTP or tg:// URL to be opened when the button is pressed. Links tg://user?id=<user_id>
    /// can be used to mention a user by their identifier without using a username, if this is allowed by
    /// their privacy settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Optional . Data to be sent in a callback query to the bot when the button is pressed, 1-64 bytes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_data: Option<String>,
    /// Optional . Description of the Web App that will be launched when the user presses the button. The
    /// Web App will be able to send an arbitrary message on behalf of the user using the method
    /// answerWebAppQuery . Available only in private chats between a user and the bot. Not supported for
    /// messages sent on behalf of a business account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_app: Option<WebAppInfo>,
    /// Optional . An HTTPS URL used to automatically authorize the user. Can be used as a replacement for
    /// the Telegram Login Widget . Not supported for ephemeral messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login_url: Option<LoginUrl>,
    /// Optional . If set, pressing the button will prompt the user to select one of their chats, open
    /// that chat and insert the bot's username and the specified inline query in the input field. May be
    /// empty, in which case just the bot's username will be inserted. Not supported for messages sent in
    /// channel direct messages chats and on behalf of a business account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch_inline_query: Option<String>,
    /// Optional . If set, pressing the button will insert the bot's username and the specified inline
    /// query in the current chat's input field. May be empty, in which case only the bot's username will
    /// be inserted. Not supported in channels and for messages sent in channel direct messages chats and
    /// on behalf of a business account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch_inline_query_current_chat: Option<String>,
    /// Optional . If set, pressing the button will prompt the user to select one of their chats of the
    /// specified type, open that chat and insert the bot's username and the specified inline query in the
    /// input field. Not supported for messages sent in channel direct messages chats and on behalf of a
    /// business account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch_inline_query_chosen_chat: Option<SwitchInlineQueryChosenChat>,
    /// Optional . A button that copies the specified text to the clipboard
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_text: Option<CopyTextButton>,
    /// Optional . If set, then the button is disabled and does nothing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled: Option<DisabledButton>,
}

/// `RichTextAnchor` — see the [official definition](https://core.telegram.org/bots/api#richtextanchor).
/// An anchor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextAnchor {
    /// Type of the rich text, always “anchor”
    pub r#type: String,
    /// The name of the anchor
    pub name: String,
}

impl Default for RichTextAnchor {
    fn default() -> Self {
        Self {
            r#type: "anchor".to_owned(),
            name: Default::default(),
        }
    }
}

/// `RichTextAnchorLink` — see the [official definition](https://core.telegram.org/bots/api#richtextanchorlink).
/// A link to an anchor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextAnchorLink {
    /// Type of the rich text, always “anchor_link”
    pub r#type: String,
    /// The link text
    pub text: Box<RichText>,
    /// The name of the anchor. If the name is empty, then the link brings back to the top of the message.
    pub anchor_name: String,
}

/// `RichTextBankCardNumber` — see the [official definition](https://core.telegram.org/bots/api#richtextbankcardnumber).
/// A text with a bank card number.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextBankCardNumber {
    /// Type of the rich text, always “bank_card_number”
    pub r#type: String,
    /// The text
    pub text: Box<RichText>,
    /// The bank card number
    pub bank_card_number: String,
}

/// `RichTextBold` — see the [official definition](https://core.telegram.org/bots/api#richtextbold).
/// A bold text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextBold {
    /// Type of the rich text, always “bold”
    pub r#type: String,
    /// The text
    pub text: Box<RichText>,
}

/// `RichTextBotCommand` — see the [official definition](https://core.telegram.org/bots/api#richtextbotcommand).
/// A bot command.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextBotCommand {
    /// Type of the rich text, always “bot_command”
    pub r#type: String,
    /// The text
    pub text: Box<RichText>,
    /// The bot command
    pub bot_command: String,
}

/// `RichTextButton` — see the [official definition](https://core.telegram.org/bots/api#richtextbutton).
/// A button.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextButton {
    /// Type of the rich text, always “button”
    pub r#type: String,
    /// The button
    pub button: Box<RichMessageButton>,
}

/// `RichTextCashtag` — see the [official definition](https://core.telegram.org/bots/api#richtextcashtag).
/// A cashtag.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextCashtag {
    /// Type of the rich text, always “cashtag”
    pub r#type: String,
    /// The text
    pub text: Box<RichText>,
    /// The cashtag
    pub cashtag: String,
}

/// `RichTextCode` — see the [official definition](https://core.telegram.org/bots/api#richtextcode).
/// A monowidth text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextCode {
    /// Type of the rich text, always “code”
    pub r#type: String,
    /// The text
    pub text: Box<RichText>,
}

/// `RichTextCustomEmoji` — see the [official definition](https://core.telegram.org/bots/api#richtextcustomemoji).
/// A custom emoji.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextCustomEmoji {
    /// Type of the rich text, always “custom_emoji”
    pub r#type: String,
    /// Unique identifier of the custom emoji. Use getCustomEmojiStickers to get full information about
    /// the sticker.
    pub custom_emoji_id: String,
    /// Alternative emoji for the custom emoji
    pub alternative_text: String,
}

impl Default for RichTextCustomEmoji {
    fn default() -> Self {
        Self {
            r#type: "custom_emoji".to_owned(),
            custom_emoji_id: Default::default(),
            alternative_text: Default::default(),
        }
    }
}

/// `RichTextDateTime` — see the [official definition](https://core.telegram.org/bots/api#richtextdatetime).
/// Formatted date and time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextDateTime {
    /// Type of the rich text, always “date_time”
    pub r#type: String,
    /// The text
    pub text: Box<RichText>,
    /// The Unix time associated with the entity
    pub unix_time: i64,
    /// The string that defines the formatting of the date and time. See date-time entity formatting for
    /// more details.
    pub date_time_format: String,
}

/// `RichTextEmailAddress` — see the [official definition](https://core.telegram.org/bots/api#richtextemailaddress).
/// A text with an email address.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextEmailAddress {
    /// Type of the rich text, always “email_address”
    pub r#type: String,
    /// The text
    pub text: Box<RichText>,
    /// The email address
    pub email_address: String,
}

/// `RichTextHashtag` — see the [official definition](https://core.telegram.org/bots/api#richtexthashtag).
/// A hashtag.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextHashtag {
    /// Type of the rich text, always “hashtag”
    pub r#type: String,
    /// The text
    pub text: Box<RichText>,
    /// The hashtag
    pub hashtag: String,
}

/// `RichTextItalic` — see the [official definition](https://core.telegram.org/bots/api#richtextitalic).
/// An italicized text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextItalic {
    /// Type of the rich text, always “italic”
    pub r#type: String,
    /// The text
    pub text: Box<RichText>,
}

/// `RichTextMarked` — see the [official definition](https://core.telegram.org/bots/api#richtextmarked).
/// A marked text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextMarked {
    /// Type of the rich text, always “marked”
    pub r#type: String,
    /// The text
    pub text: Box<RichText>,
}

/// `RichTextMathematicalExpression` — see the [official definition](https://core.telegram.org/bots/api#richtextmathematicalexpression).
/// A mathematical expression.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextMathematicalExpression {
    /// Type of the rich text, always “mathematical_expression”
    pub r#type: String,
    /// The expression in LaTeX format
    pub expression: String,
}

impl Default for RichTextMathematicalExpression {
    fn default() -> Self {
        Self {
            r#type: "mathematical_expression".to_owned(),
            expression: Default::default(),
        }
    }
}

/// `RichTextMention` — see the [official definition](https://core.telegram.org/bots/api#richtextmention).
/// A mention by a username.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextMention {
    /// Type of the rich text, always “mention”
    pub r#type: String,
    /// The text
    pub text: Box<RichText>,
    /// The username
    pub username: String,
}

/// `RichTextPhoneNumber` — see the [official definition](https://core.telegram.org/bots/api#richtextphonenumber).
/// A text with a phone number.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextPhoneNumber {
    /// Type of the rich text, always “phone_number”
    pub r#type: String,
    /// The text
    pub text: Box<RichText>,
    /// The phone number
    pub phone_number: String,
}

/// `RichTextReference` — see the [official definition](https://core.telegram.org/bots/api#richtextreference).
/// A reference.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextReference {
    /// Type of the rich text, always “reference”
    pub r#type: String,
    /// Text of the reference
    pub text: Box<RichText>,
    /// The name of the reference
    pub name: String,
}

/// `RichTextReferenceLink` — see the [official definition](https://core.telegram.org/bots/api#richtextreferencelink).
/// A link to a reference.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextReferenceLink {
    /// Type of the rich text, always “reference_link”
    pub r#type: String,
    /// The link text
    pub text: Box<RichText>,
    /// The name of the reference
    pub reference_name: String,
}

/// `RichTextSpoiler` — see the [official definition](https://core.telegram.org/bots/api#richtextspoiler).
/// A text covered by a spoiler.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextSpoiler {
    /// Type of the rich text, always “spoiler”
    pub r#type: String,
    /// The text
    pub text: Box<RichText>,
}

/// `RichTextStrikethrough` — see the [official definition](https://core.telegram.org/bots/api#richtextstrikethrough).
/// A strikethrough text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextStrikethrough {
    /// Type of the rich text, always “strikethrough”
    pub r#type: String,
    /// The text
    pub text: Box<RichText>,
}

/// `RichTextSubscript` — see the [official definition](https://core.telegram.org/bots/api#richtextsubscript).
/// A subscript text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextSubscript {
    /// Type of the rich text, always “subscript”
    pub r#type: String,
    /// The text
    pub text: Box<RichText>,
}

/// `RichTextSuperscript` — see the [official definition](https://core.telegram.org/bots/api#richtextsuperscript).
/// A superscript text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextSuperscript {
    /// Type of the rich text, always “superscript”
    pub r#type: String,
    /// The text
    pub text: Box<RichText>,
}

/// `RichTextTextMention` — see the [official definition](https://core.telegram.org/bots/api#richtexttextmention).
/// A mention of a Telegram user by their identifier.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextTextMention {
    /// Type of the rich text, always “text_mention”
    pub r#type: String,
    /// The text
    pub text: Box<RichText>,
    /// The mentioned user
    pub user: User,
}

/// `RichTextUnderline` — see the [official definition](https://core.telegram.org/bots/api#richtextunderline).
/// An underlined text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextUnderline {
    /// Type of the rich text, always “underline”
    pub r#type: String,
    /// The text
    pub text: Box<RichText>,
}

/// `RichTextUrl` — see the [official definition](https://core.telegram.org/bots/api#richtexturl).
/// A text with a link.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextUrl {
    /// Type of the rich text, always “url”
    pub r#type: String,
    /// The text
    pub text: Box<RichText>,
    /// URL of the link
    pub url: String,
}

/// `SentGuestMessage` — see the [official definition](https://core.telegram.org/bots/api#sentguestmessage).
/// Describes an inline message sent by a guest bot.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SentGuestMessage {
    /// Identifier of the sent inline message
    pub inline_message_id: String,
}

/// `SentWebAppMessage` — see the [official definition](https://core.telegram.org/bots/api#sentwebappmessage).
/// Describes an inline message sent by a Web App on behalf of a user.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SentWebAppMessage {
    /// Optional . Identifier of the sent inline message. Available only if there is an inline keyboard
    /// attached to the message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
}

/// `SharedUser` — see the [official definition](https://core.telegram.org/bots/api#shareduser).
/// This object contains information about a user that was shared with the bot using a
/// KeyboardButtonRequestUsers button.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SharedUser {
    /// Identifier of the shared user. This number may have more than 32 significant bits and some
    /// programming languages may have difficulty/silent defects in interpreting it. But it has at most 52
    /// significant bits, so 64-bit integers or double-precision float types are safe for storing these
    /// identifiers. The bot may not have access to the user and could be unable to use this identifier,
    /// unless the user is already known to the bot by some other means.
    pub user_id: i64,
    /// Optional . First name of the user, if the name was requested by the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Optional . Last name of the user, if the name was requested by the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Optional . Username of the user, if the username was requested by the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Optional . Available sizes of the chat photo, if the photo was requested by the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<Vec<PhotoSize>>,
}

/// `ShippingAddress` — see the [official definition](https://core.telegram.org/bots/api#shippingaddress).
/// This object represents a shipping address.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ShippingAddress {
    /// Two-letter ISO 3166-1 alpha-2 country code
    pub country_code: String,
    /// State, if applicable
    pub state: String,
    /// City
    pub city: String,
    /// First line for the address
    pub street_line1: String,
    /// Second line for the address
    pub street_line2: String,
    /// Address post code
    pub post_code: String,
}

/// `ShippingOption` — see the [official definition](https://core.telegram.org/bots/api#shippingoption).
/// This object represents one shipping option.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ShippingOption {
    /// Shipping option identifier
    pub id: String,
    /// Option title
    pub title: String,
    /// List of price portions
    pub prices: Vec<LabeledPrice>,
}

/// `ShippingQuery` — see the [official definition](https://core.telegram.org/bots/api#shippingquery).
/// This object contains information about an incoming shipping query.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ShippingQuery {
    /// Unique query identifier
    pub id: String,
    /// User who sent the query
    pub from: User,
    /// Bot-specified invoice payload
    pub invoice_payload: String,
    /// User specified shipping address
    pub shipping_address: ShippingAddress,
}

/// `StarAmount` — see the [official definition](https://core.telegram.org/bots/api#staramount).
/// Describes an amount of Telegram Stars.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StarAmount {
    /// Integer amount of Telegram Stars, rounded to 0; can be negative
    pub amount: i64,
    /// Optional . The number of 1/1000000000 shares of Telegram Stars; from -999999999 to 999999999; can
    /// be negative if and only if amount is non-positive
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nanostar_amount: Option<i64>,
}

/// `StarTransaction` — see the [official definition](https://core.telegram.org/bots/api#startransaction).
/// Describes a Telegram Star transaction. Note that if the buyer initiates a chargeback with the
/// payment provider from whom they acquired Stars (e.g., Apple, Google) following this transaction,
/// the refunded Stars will be deducted from the bot's balance. This is outside of Telegram's control.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StarTransaction {
    /// Unique identifier of the transaction. Coincides with the identifier of the original transaction
    /// for refund transactions. Coincides with SuccessfulPayment.telegram_payment_charge_id for
    /// successful incoming payments from users.
    pub id: String,
    /// Integer amount of Telegram Stars transferred by the transaction
    pub amount: i64,
    /// Optional . The number of 1/1000000000 shares of Telegram Stars transferred by the transaction;
    /// from 0 to 999999999
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nanostar_amount: Option<i64>,
    /// Date the transaction was created in Unix time
    pub date: i64,
    /// Optional . Source of an incoming transaction (e.g., a user purchasing goods or services, Fragment
    /// refunding a failed withdrawal). Only for incoming transactions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<TransactionPartner>,
    /// Optional . Receiver of an outgoing transaction (e.g., a user for a purchase refund, Fragment for a
    /// withdrawal). Only for outgoing transactions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receiver: Option<TransactionPartner>,
}

/// `StarTransactions` — see the [official definition](https://core.telegram.org/bots/api#startransactions).
/// Contains a list of Telegram Star transactions.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StarTransactions {
    /// The list of transactions
    pub transactions: Vec<StarTransaction>,
}

/// `Sticker` — see the [official definition](https://core.telegram.org/bots/api#sticker).
/// This object represents a sticker.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sticker {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different
    /// bots. Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Type of the sticker, currently one of “regular”, “mask”, “custom_emoji”. The type of the sticker
    /// is independent from its format, which is determined by the fields is_animated and is_video .
    pub r#type: String,
    /// Sticker width
    pub width: i64,
    /// Sticker height
    pub height: i64,
    /// True , if the sticker is animated
    pub is_animated: bool,
    /// True , if the sticker is a video sticker
    pub is_video: bool,
    /// Optional . Sticker thumbnail in the .WEBP or .JPG format
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<PhotoSize>,
    /// Optional . Emoji associated with the sticker
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emoji: Option<String>,
    /// Optional . Name of the sticker set to which the sticker belongs
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_name: Option<String>,
    /// Optional . For premium regular stickers, premium animation for the sticker
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub premium_animation: Option<File>,
    /// Optional . For mask stickers, the position where the mask should be placed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask_position: Option<MaskPosition>,
    /// Optional . For custom emoji stickers, unique identifier of the custom emoji
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_emoji_id: Option<String>,
    /// Optional . True , if the sticker must be repainted to a text color in messages, the color of the
    /// Telegram Premium badge in emoji status, white color on chat photos, or another appropriate color
    /// in other places
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs_repainting: Option<bool>,
    /// Optional . File size in bytes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}

/// `StickerSet` — see the [official definition](https://core.telegram.org/bots/api#stickerset).
/// This object represents a sticker set.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StickerSet {
    /// Sticker set name
    pub name: String,
    /// Sticker set title
    pub title: String,
    /// Type of stickers in the set, currently one of “regular”, “mask”, “custom_emoji”
    pub sticker_type: String,
    /// List of all set stickers
    pub stickers: Vec<Sticker>,
    /// Optional . Sticker set thumbnail in the .WEBP, .TGS, or .WEBM format
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<PhotoSize>,
}

/// `Story` — see the [official definition](https://core.telegram.org/bots/api#story).
/// This object represents a story.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Story {
    /// Chat that posted the story
    pub chat: Chat,
    /// Unique identifier for the story in the chat
    pub id: i64,
}

/// `StoryArea` — see the [official definition](https://core.telegram.org/bots/api#storyarea).
/// Describes a clickable area on a story media.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoryArea {
    /// Position of the area
    pub position: StoryAreaPosition,
    /// Type of the area
    pub r#type: StoryAreaType,
}

/// `StoryAreaPosition` — see the [official definition](https://core.telegram.org/bots/api#storyareaposition).
/// Describes the position of a clickable area within a story.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StoryAreaPosition {
    /// The abscissa of the area's center, as a percentage of the media width
    pub x_percentage: f64,
    /// The ordinate of the area's center, as a percentage of the media height
    pub y_percentage: f64,
    /// The width of the area's rectangle, as a percentage of the media width
    pub width_percentage: f64,
    /// The height of the area's rectangle, as a percentage of the media height
    pub height_percentage: f64,
    /// The clockwise rotation angle of the rectangle, in degrees; 0-360
    pub rotation_angle: f64,
    /// The radius of the rectangle corner rounding, as a percentage of the media width
    pub corner_radius_percentage: f64,
}

/// `StoryAreaTypeLink` — see the [official definition](https://core.telegram.org/bots/api#storyareatypelink).
/// Describes a story area pointing to an HTTP or tg:// link. Currently, a story can have up to 3 link
/// areas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoryAreaTypeLink {
    /// Type of the area, always “link”
    pub r#type: String,
    /// HTTP or tg:// URL to be opened when the area is clicked
    pub url: String,
}

impl Default for StoryAreaTypeLink {
    fn default() -> Self {
        Self {
            r#type: "link".to_owned(),
            url: Default::default(),
        }
    }
}

/// `StoryAreaTypeLocation` — see the [official definition](https://core.telegram.org/bots/api#storyareatypelocation).
/// Describes a story area pointing to a location. Currently, a story can have up to 10 location
/// areas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoryAreaTypeLocation {
    /// Type of the area, always “location”
    pub r#type: String,
    /// Location latitude in degrees
    pub latitude: f64,
    /// Location longitude in degrees
    pub longitude: f64,
    /// Optional . Address of the location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<LocationAddress>,
}

impl Default for StoryAreaTypeLocation {
    fn default() -> Self {
        Self {
            r#type: "location".to_owned(),
            latitude: Default::default(),
            longitude: Default::default(),
            address: None,
        }
    }
}

/// `StoryAreaTypeSuggestedReaction` — see the [official definition](https://core.telegram.org/bots/api#storyareatypesuggestedreaction).
/// Describes a story area pointing to a suggested reaction. Currently, a story can have up to 5
/// suggested reaction areas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoryAreaTypeSuggestedReaction {
    /// Type of the area, always “suggested_reaction”
    pub r#type: String,
    /// Type of the reaction
    pub reaction_type: ReactionType,
    /// Optional . Pass True if the reaction area has a dark background
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_dark: Option<bool>,
    /// Optional . Pass True if reaction area corner is flipped
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_flipped: Option<bool>,
}

/// `StoryAreaTypeUniqueGift` — see the [official definition](https://core.telegram.org/bots/api#storyareatypeuniquegift).
/// Describes a story area pointing to a unique gift. Currently, a story can have at most 1 unique
/// gift area.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoryAreaTypeUniqueGift {
    /// Type of the area, always “unique_gift”
    pub r#type: String,
    /// Unique name of the gift
    pub name: String,
}

impl Default for StoryAreaTypeUniqueGift {
    fn default() -> Self {
        Self {
            r#type: "unique_gift".to_owned(),
            name: Default::default(),
        }
    }
}

/// `StoryAreaTypeWeather` — see the [official definition](https://core.telegram.org/bots/api#storyareatypeweather).
/// Describes a story area containing weather information. Currently, a story can have up to 3 weather
/// areas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoryAreaTypeWeather {
    /// Type of the area, always “weather”
    pub r#type: String,
    /// Temperature, in degree Celsius
    pub temperature: f64,
    /// Emoji representing the weather
    pub emoji: String,
    /// A color of the area background in the ARGB format
    pub background_color: i64,
}

impl Default for StoryAreaTypeWeather {
    fn default() -> Self {
        Self {
            r#type: "weather".to_owned(),
            temperature: Default::default(),
            emoji: Default::default(),
            background_color: Default::default(),
        }
    }
}

/// `SuccessfulPayment` — see the [official definition](https://core.telegram.org/bots/api#successfulpayment).
/// This object contains basic information about a successful payment. Note that if the buyer
/// initiates a chargeback with the relevant payment provider following this transaction, the funds
/// may be debited from your balance. This is outside of Telegram's control.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SuccessfulPayment {
    /// Three-letter ISO 4217 currency code, or “XTR” for payments in Telegram Stars
    pub currency: String,
    /// Total price in the smallest units of the currency (integer, not float/double). For example, for a
    /// price of US$ 1.45 pass amount = 145 . See the exp parameter in currencies.json , it shows the
    /// number of digits past the decimal point for each currency (2 for the majority of currencies).
    pub total_amount: i64,
    /// Bot-specified invoice payload
    pub invoice_payload: String,
    /// Optional . Expiration date of the subscription, in Unix time; for recurring payments only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription_expiration_date: Option<i64>,
    /// Optional . True , if the payment is a recurring payment for a subscription
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_recurring: Option<bool>,
    /// Optional . True , if the payment is the first payment for a subscription
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_first_recurring: Option<bool>,
    /// Optional . Identifier of the shipping option chosen by the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipping_option_id: Option<String>,
    /// Optional . Order information provided by the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_info: Option<OrderInfo>,
    /// Telegram payment identifier
    pub telegram_payment_charge_id: String,
    /// Provider payment identifier
    pub provider_payment_charge_id: String,
}

/// `SuggestedPostApprovalFailed` — see the [official definition](https://core.telegram.org/bots/api#suggestedpostapprovalfailed).
/// Describes a service message about the failed approval of a suggested post. Currently, only caused
/// by insufficient user funds at the time of approval.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostApprovalFailed {
    /// Optional . Message containing the suggested post whose approval has failed. Note that the Message
    /// object in this field will not contain the reply_to_message field even if it itself is a reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_message: Option<Box<Message>>,
    /// Expected price of the post
    pub price: SuggestedPostPrice,
}

/// `SuggestedPostApproved` — see the [official definition](https://core.telegram.org/bots/api#suggestedpostapproved).
/// Describes a service message about the approval of a suggested post.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostApproved {
    /// Optional . Message containing the suggested post. Note that the Message object in this field will
    /// not contain the reply_to_message field even if it itself is a reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_message: Option<Box<Message>>,
    /// Optional . Amount paid for the post
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<SuggestedPostPrice>,
    /// Date when the post will be published
    pub send_date: i64,
}

/// `SuggestedPostDeclined` — see the [official definition](https://core.telegram.org/bots/api#suggestedpostdeclined).
/// Describes a service message about the rejection of a suggested post.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostDeclined {
    /// Optional . Message containing the suggested post. Note that the Message object in this field will
    /// not contain the reply_to_message field even if it itself is a reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_message: Option<Box<Message>>,
    /// Optional . Comment with which the post was declined
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

/// `SuggestedPostInfo` — see the [official definition](https://core.telegram.org/bots/api#suggestedpostinfo).
/// Contains information about a suggested post.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostInfo {
    /// State of the suggested post. Currently, it can be one of “pending”, “approved”, “declined”.
    pub state: String,
    /// Optional . Proposed price of the post. If the field is omitted, then the post is unpaid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<SuggestedPostPrice>,
    /// Optional . Proposed send date of the post. If the field is omitted, then the post can be published
    /// at any time within 30 days at the sole discretion of the user or administrator who approves it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_date: Option<i64>,
}

/// `SuggestedPostPaid` — see the [official definition](https://core.telegram.org/bots/api#suggestedpostpaid).
/// Describes a service message about a successful payment for a suggested post.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostPaid {
    /// Optional . Message containing the suggested post. Note that the Message object in this field will
    /// not contain the reply_to_message field even if it itself is a reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_message: Option<Box<Message>>,
    /// Currency in which the payment was made. Currently, one of “XTR” for Telegram Stars or “TON” for
    /// TON grams.
    pub currency: String,
    /// Optional . The amount of the currency that was received by the channel in nanograms; for payments
    /// in TON grams only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    /// Optional . The amount of Telegram Stars that was received by the channel; for payments in Telegram
    /// Stars only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub star_amount: Option<StarAmount>,
}

/// `SuggestedPostParameters` — see the [official definition](https://core.telegram.org/bots/api#suggestedpostparameters).
/// Contains parameters of a post that is being suggested by the bot.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostParameters {
    /// Optional . Proposed price for the post. If the field is omitted, then the post is unpaid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<SuggestedPostPrice>,
    /// Optional . Proposed send date of the post. If specified, then the date must be between 300 second
    /// and 2678400 seconds (30 days) in the future. If the field is omitted, then the post can be
    /// published at any time within 30 days at the sole discretion of the user who approves it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_date: Option<i64>,
}

/// `SuggestedPostPrice` — see the [official definition](https://core.telegram.org/bots/api#suggestedpostprice).
/// Describes the price of a suggested post.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostPrice {
    /// Currency in which the post will be paid. Currently, must be one of “XTR” for Telegram Stars or
    /// “TON” for TON grams.
    pub currency: String,
    /// The amount of the currency that will be paid for the post in the smallest units of the currency,
    /// i.e. Telegram Stars or nanograms. Currently, price in Telegram Stars must be between 5 and 100000,
    /// and price in nanograms must be between 10000000 and 10000000000000.
    pub amount: i64,
}

/// `SuggestedPostRefunded` — see the [official definition](https://core.telegram.org/bots/api#suggestedpostrefunded).
/// Describes a service message about a payment refund for a suggested post.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostRefunded {
    /// Optional . Message containing the suggested post. Note that the Message object in this field will
    /// not contain the reply_to_message field even if it itself is a reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_message: Option<Box<Message>>,
    /// Reason for the refund. Currently, one of “post_deleted” if the post was deleted within 24 hours of
    /// being posted or removed from scheduled messages without being posted, or “payment_refunded” if the
    /// payer refunded their payment.
    pub reason: String,
}

/// `SwitchInlineQueryChosenChat` — see the [official definition](https://core.telegram.org/bots/api#switchinlinequerychosenchat).
/// This object represents an inline button that switches the current user to inline mode in a chosen
/// chat, with an optional default inline query.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SwitchInlineQueryChosenChat {
    /// Optional . The default inline query to be inserted in the input field. If left empty, only the
    /// bot's username will be inserted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Optional . True , if private chats with users can be chosen
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_user_chats: Option<bool>,
    /// Optional . True , if private chats with bots can be chosen
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_bot_chats: Option<bool>,
    /// Optional . True , if group and supergroup chats can be chosen
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_group_chats: Option<bool>,
    /// Optional . True , if channel chats can be chosen
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_channel_chats: Option<bool>,
}

/// `TextQuote` — see the [official definition](https://core.telegram.org/bots/api#textquote).
/// This object contains information about the quoted part of a message that is replied to by the
/// given message.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TextQuote {
    /// Text of the quoted part of a message that is replied to by the given message
    pub text: String,
    /// Optional . Special entities that appear in the quote. Currently, only bold , italic , underline ,
    /// strikethrough , spoiler , custom_emoji , and date_time entities are kept in quotes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<MessageEntity>>,
    /// Approximate quote position in the original message in UTF-16 code units as specified by the sender
    pub position: i64,
    /// Optional . True , if the quote was chosen manually by the message sender. Otherwise, the quote was
    /// added automatically by the server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_manual: Option<bool>,
}

/// `TransactionPartnerAffiliateProgram` — see the [official definition](https://core.telegram.org/bots/api#transactionpartneraffiliateprogram).
/// Describes the affiliate program that issued the affiliate commission received via this
/// transaction.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TransactionPartnerAffiliateProgram {
    /// Type of the transaction partner, always “affiliate_program”
    pub r#type: String,
    /// Optional . Information about the bot that sponsored the affiliate program
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sponsor_user: Option<User>,
    /// The number of Telegram Stars received by the bot for each 1000 Telegram Stars received by the
    /// affiliate program sponsor from referred users
    pub commission_per_mille: i64,
}

impl Default for TransactionPartnerAffiliateProgram {
    fn default() -> Self {
        Self {
            r#type: "affiliate_program".to_owned(),
            sponsor_user: None,
            commission_per_mille: Default::default(),
        }
    }
}

/// `TransactionPartnerChat` — see the [official definition](https://core.telegram.org/bots/api#transactionpartnerchat).
/// Describes a transaction with a chat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TransactionPartnerChat {
    /// Type of the transaction partner, always “chat”
    pub r#type: String,
    /// Information about the chat
    pub chat: Chat,
    /// Optional . The gift sent to the chat by the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift: Option<Gift>,
}

impl Default for TransactionPartnerChat {
    fn default() -> Self {
        Self {
            r#type: "chat".to_owned(),
            chat: Default::default(),
            gift: None,
        }
    }
}

/// `TransactionPartnerFragment` — see the [official definition](https://core.telegram.org/bots/api#transactionpartnerfragment).
/// Describes a withdrawal transaction with Fragment.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TransactionPartnerFragment {
    /// Type of the transaction partner, always “fragment”
    pub r#type: String,
    /// Optional . State of the transaction if the transaction is outgoing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withdrawal_state: Option<RevenueWithdrawalState>,
}

impl Default for TransactionPartnerFragment {
    fn default() -> Self {
        Self {
            r#type: "fragment".to_owned(),
            withdrawal_state: None,
        }
    }
}

/// `TransactionPartnerOther` — see the [official definition](https://core.telegram.org/bots/api#transactionpartnerother).
/// Describes a transaction with an unknown source or recipient.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TransactionPartnerOther {
    /// Type of the transaction partner, always “other”
    pub r#type: String,
}

impl Default for TransactionPartnerOther {
    fn default() -> Self {
        Self {
            r#type: "other".to_owned(),
        }
    }
}

/// `TransactionPartnerTelegramAds` — see the [official definition](https://core.telegram.org/bots/api#transactionpartnertelegramads).
/// Describes a withdrawal transaction to the Telegram Ads platform.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TransactionPartnerTelegramAds {
    /// Type of the transaction partner, always “telegram_ads”
    pub r#type: String,
}

impl Default for TransactionPartnerTelegramAds {
    fn default() -> Self {
        Self {
            r#type: "telegram_ads".to_owned(),
        }
    }
}

/// `TransactionPartnerTelegramApi` — see the [official definition](https://core.telegram.org/bots/api#transactionpartnertelegramapi).
/// Describes a transaction with payment for paid broadcasting .
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TransactionPartnerTelegramApi {
    /// Type of the transaction partner, always “telegram_api”
    pub r#type: String,
    /// The number of successful requests that exceeded regular limits and were therefore billed
    pub request_count: i64,
}

impl Default for TransactionPartnerTelegramApi {
    fn default() -> Self {
        Self {
            r#type: "telegram_api".to_owned(),
            request_count: Default::default(),
        }
    }
}

/// `TransactionPartnerUser` — see the [official definition](https://core.telegram.org/bots/api#transactionpartneruser).
/// Describes a transaction with a user.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TransactionPartnerUser {
    /// Type of the transaction partner, always “user”
    pub r#type: String,
    /// Type of the transaction, currently one of “invoice_payment” for payments via invoices,
    /// “paid_media_payment” for payments for paid media, “gift_purchase” for gifts sent by the bot,
    /// “premium_purchase” for Telegram Premium subscriptions gifted by the bot,
    /// “business_account_transfer” for direct transfers from managed business accounts
    pub transaction_type: String,
    /// Information about the user
    pub user: User,
    /// Optional . Information about the affiliate that received a commission via this transaction. Can be
    /// available only for “invoice_payment” and “paid_media_payment” transactions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affiliate: Option<AffiliateInfo>,
    /// Optional . Bot-specified invoice payload. Can be available only for “invoice_payment”
    /// transactions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoice_payload: Option<String>,
    /// Optional . The duration of the paid subscription. Can be available only for “invoice_payment”
    /// transactions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription_period: Option<i64>,
    /// Optional . Information about the paid media bought by the user; for “paid_media_payment”
    /// transactions only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_media: Option<Vec<PaidMedia>>,
    /// Optional . Bot-specified paid media payload. Can be available only for “paid_media_payment”
    /// transactions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_media_payload: Option<String>,
    /// Optional . The gift sent to the user by the bot; for “gift_purchase” transactions only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift: Option<Gift>,
    /// Optional . Number of months the gifted Telegram Premium subscription will be active for; for
    /// “premium_purchase” transactions only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub premium_subscription_duration: Option<i64>,
}

impl Default for TransactionPartnerUser {
    fn default() -> Self {
        Self {
            r#type: "user".to_owned(),
            transaction_type: Default::default(),
            user: Default::default(),
            affiliate: None,
            invoice_payload: None,
            subscription_period: None,
            paid_media: None,
            paid_media_payload: None,
            gift: None,
            premium_subscription_duration: None,
        }
    }
}

/// `UniqueGift` — see the [official definition](https://core.telegram.org/bots/api#uniquegift).
/// This object describes a unique gift that was upgraded from a regular gift.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UniqueGift {
    /// Identifier of the regular gift from which the gift was upgraded
    pub gift_id: String,
    /// Human-readable name of the regular gift from which this unique gift was upgraded
    pub base_name: String,
    /// Unique name of the gift. This name can be used in https://t.me/nft/... links and story areas.
    pub name: String,
    /// Unique number of the upgraded gift among gifts upgraded from the same regular gift
    pub number: i64,
    /// Model of the gift
    pub model: UniqueGiftModel,
    /// Symbol of the gift
    pub symbol: UniqueGiftSymbol,
    /// Backdrop of the gift
    pub backdrop: UniqueGiftBackdrop,
    /// Optional . True , if the original regular gift was exclusively purchaseable by Telegram Premium
    /// subscribers
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_premium: Option<bool>,
    /// Optional . True , if the gift was used to craft another gift and isn't available anymore
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_burned: Option<bool>,
    /// Optional . True , if the gift is assigned from the TON blockchain and can't be resold or
    /// transferred in Telegram
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_from_blockchain: Option<bool>,
    /// Optional . The color scheme that can be used by the gift's owner for the chat's name, replies to
    /// messages and link previews; for business account gifts and gifts that are currently on sale only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colors: Option<UniqueGiftColors>,
    /// Optional . Information about the chat that published the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher_chat: Option<Chat>,
}

/// `UniqueGiftBackdrop` — see the [official definition](https://core.telegram.org/bots/api#uniquegiftbackdrop).
/// This object describes the backdrop of a unique gift.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UniqueGiftBackdrop {
    /// Name of the backdrop
    pub name: String,
    /// Colors of the backdrop
    pub colors: UniqueGiftBackdropColors,
    /// The number of unique gifts that receive this backdrop for every 1000 gifts upgraded
    pub rarity_per_mille: i64,
}

/// `UniqueGiftBackdropColors` — see the [official definition](https://core.telegram.org/bots/api#uniquegiftbackdropcolors).
/// This object describes the colors of the backdrop of a unique gift.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UniqueGiftBackdropColors {
    /// The color in the center of the backdrop in RGB format
    pub center_color: i64,
    /// The color on the edges of the backdrop in RGB format
    pub edge_color: i64,
    /// The color to be applied to the symbol in RGB format
    pub symbol_color: i64,
    /// The color for the text on the backdrop in RGB format
    pub text_color: i64,
}

/// `UniqueGiftColors` — see the [official definition](https://core.telegram.org/bots/api#uniquegiftcolors).
/// This object contains information about the color scheme for a user's name, message replies and
/// link previews based on a unique gift.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UniqueGiftColors {
    /// Custom emoji identifier of the unique gift's model
    pub model_custom_emoji_id: String,
    /// Custom emoji identifier of the unique gift's symbol
    pub symbol_custom_emoji_id: String,
    /// Main color used in light themes; RGB format
    pub light_theme_main_color: i64,
    /// List of 1-3 additional colors used in light themes; RGB format
    pub light_theme_other_colors: Vec<i64>,
    /// Main color used in dark themes; RGB format
    pub dark_theme_main_color: i64,
    /// List of 1-3 additional colors used in dark themes; RGB format
    pub dark_theme_other_colors: Vec<i64>,
}

/// `UniqueGiftInfo` — see the [official definition](https://core.telegram.org/bots/api#uniquegiftinfo).
/// Describes a service message about a unique gift that was sent or received.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UniqueGiftInfo {
    /// Information about the gift
    pub gift: UniqueGift,
    /// Origin of the gift. Currently, either “upgrade” for gifts upgraded from regular gifts, “transfer”
    /// for gifts transferred from other users or channels, “resale” for gifts bought from other users,
    /// “gifted_upgrade” for upgrades purchased after the gift was sent, or “offer” for gifts bought or
    /// sold through gift purchase offers.
    pub origin: String,
    /// Optional . Text of the message that was added to the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Optional . Special entities that appear in the text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<MessageEntity>>,
    /// Optional . True , if the sender and gift text are shown only to the gift receiver; otherwise,
    /// everyone will be able to see them
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_private: Option<bool>,
    /// Optional . For gifts bought from other users, the currency in which the payment for the gift was
    /// done. Currently, one of “XTR” for Telegram Stars or “TON” for TON grams.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_resale_currency: Option<String>,
    /// Optional . For gifts bought from other users, the price paid for the gift in either Telegram Stars
    /// or nanograms
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_resale_amount: Option<i64>,
    /// Optional . Unique identifier of the received gift for the bot; only present for gifts received on
    /// behalf of business accounts
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owned_gift_id: Option<String>,
    /// Optional . Number of Telegram Stars that must be paid to transfer the gift; omitted if the bot
    /// cannot transfer the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transfer_star_count: Option<i64>,
    /// Optional . Point in time (Unix timestamp) when the gift can be transferred. If it is in the past,
    /// then the gift can be transferred now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_transfer_date: Option<i64>,
}

/// `UniqueGiftModel` — see the [official definition](https://core.telegram.org/bots/api#uniquegiftmodel).
/// This object describes the model of a unique gift.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UniqueGiftModel {
    /// Name of the model
    pub name: String,
    /// The sticker that represents the unique gift
    pub sticker: Sticker,
    /// The number of unique gifts that receive this model for every 1000 gift upgrades. Always 0 for
    /// crafted gifts.
    pub rarity_per_mille: i64,
    /// Optional . Rarity of the model if it is a crafted model. Currently, can be “uncommon”, “rare”,
    /// “epic”, or “legendary”.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rarity: Option<String>,
}

/// `UniqueGiftSymbol` — see the [official definition](https://core.telegram.org/bots/api#uniquegiftsymbol).
/// This object describes the symbol shown on the pattern of a unique gift.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UniqueGiftSymbol {
    /// Name of the symbol
    pub name: String,
    /// The sticker that represents the unique gift
    pub sticker: Sticker,
    /// The number of unique gifts that receive this model for every 1000 gifts upgraded
    pub rarity_per_mille: i64,
}

/// `Update` — see the [official definition](https://core.telegram.org/bots/api#update).
/// This object represents an incoming update. At most one of the optional fields can be present in
/// any given update.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Update {
    /// The update's unique identifier. Update identifiers start from a certain positive number and
    /// increase sequentially. This identifier becomes especially handy if you're using webhooks , since
    /// it allows you to ignore repeated updates or to restore the correct update sequence, should they
    /// get out of order. If there are no new updates for at least a week, then identifier of the next
    /// update will be chosen randomly instead of sequentially.
    pub update_id: i64,
    /// Optional . New incoming message of any kind - text, photo, sticker, etc.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<Message>,
    /// Optional . New version of a message that is known to the bot and was edited. This update may at
    /// times be triggered by changes to message fields that are either unavailable or not actively used
    /// by your bot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edited_message: Option<Message>,
    /// Optional . New incoming channel post of any kind - text, photo, sticker, etc.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel_post: Option<Message>,
    /// Optional . New version of a channel post that is known to the bot and was edited. This update may
    /// at times be triggered by changes to message fields that are either unavailable or not actively
    /// used by your bot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edited_channel_post: Option<Message>,
    /// Optional . The bot was connected to or disconnected from a business account, or a user edited an
    /// existing connection with the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_connection: Option<BusinessConnection>,
    /// Optional . New message from a connected business account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_message: Option<Message>,
    /// Optional . New version of a message from a connected business account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edited_business_message: Option<Message>,
    /// Optional . Messages were deleted from a connected business account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deleted_business_messages: Option<BusinessMessagesDeleted>,
    /// Optional . New guest message. The bot can use the field Message.guest_query_id and the method
    /// answerGuestQuery to send a message in response.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_message: Option<Message>,
    /// Optional . A reaction to a message was changed by a user. The bot must be an administrator in the
    /// chat and must explicitly specify "message_reaction" in the list of allowed_updates to receive
    /// these updates. The update isn't received for reactions set by bots.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_reaction: Option<MessageReactionUpdated>,
    /// Optional . Reactions to a message with anonymous reactions were changed. The bot must be an
    /// administrator in the chat and must explicitly specify "message_reaction_count" in the list of
    /// allowed_updates to receive these updates. The updates are grouped and can be sent with delay up to
    /// a few minutes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_reaction_count: Option<MessageReactionCountUpdated>,
    /// Optional . New incoming inline query
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline_query: Option<InlineQuery>,
    /// Optional . The result of an inline query that was chosen by a user and sent to their chat partner.
    /// Please see our documentation on the feedback collecting for details on how to enable these updates
    /// for your bot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_inline_result: Option<ChosenInlineResult>,
    /// Optional . New incoming callback query
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_query: Option<CallbackQuery>,
    /// Optional . New incoming shipping query. Only for invoices with flexible price.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipping_query: Option<ShippingQuery>,
    /// Optional . New incoming pre-checkout query. Contains full information about checkout.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pre_checkout_query: Option<PreCheckoutQuery>,
    /// Optional . A user purchased paid media with a non-empty payload sent by the bot in a non-channel
    /// chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purchased_paid_media: Option<PaidMediaPurchased>,
    /// Optional . New poll state. Bots receive only updates about manually stopped polls and polls, which
    /// are sent by the bot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll: Option<Poll>,
    /// Optional . A user changed their answer in a non-anonymous poll. Bots receive new votes only in
    /// polls that were sent by the bot itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_answer: Option<PollAnswer>,
    /// Optional . The bot's chat member status was updated in a chat. For private chats, this update is
    /// received only when the bot is blocked or unblocked by the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub my_chat_member: Option<ChatMemberUpdated>,
    /// Optional . A chat member's status was updated in a chat. The bot must be an administrator in the
    /// chat and must explicitly specify "chat_member" in the list of allowed_updates to receive these
    /// updates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_member: Option<ChatMemberUpdated>,
    /// Optional . A request to join the chat has been sent. The bot must have the can_invite_users
    /// administrator right in the chat to receive these updates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_join_request: Option<ChatJoinRequest>,
    /// Optional . A chat boost was added or changed. The bot must be an administrator in the chat to
    /// receive these updates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_boost: Option<ChatBoostUpdated>,
    /// Optional . A boost was removed from a chat. The bot must be an administrator in the chat to
    /// receive these updates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed_chat_boost: Option<ChatBoostRemoved>,
    /// Optional . A new bot was created to be managed by the bot, or token or owner of a managed bot was
    /// changed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub managed_bot: Option<ManagedBotUpdated>,
    /// Optional . User payment subscription has changed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription: Option<BotSubscriptionUpdated>,
    /// Optional . A user asked the bot to stop the generation of a message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped_message_generation: Option<MessageGenerationStopped>,
}

/// `User` — see the [official definition](https://core.telegram.org/bots/api#user).
/// This object represents a Telegram user or bot.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct User {
    /// Unique identifier for this user or bot. This number may have more than 32 significant bits and
    /// some programming languages may have difficulty/silent defects in interpreting it. But it has at
    /// most 52 significant bits, so a 64-bit integer or double-precision float type are safe for storing
    /// this identifier.
    pub id: i64,
    /// True , if this user is a bot
    pub is_bot: bool,
    /// User's or bot's first name
    pub first_name: String,
    /// Optional . User's or bot's last name
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Optional . User's or bot's username
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Optional . IETF language tag of the user's language
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
    /// Optional . True , if this user is a Telegram Premium user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_premium: Option<bool>,
    /// Optional . True , if this user added the bot to the attachment menu
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_to_attachment_menu: Option<bool>,
    /// Optional . True , if the bot can be invited to groups. Returned only in getMe .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_join_groups: Option<bool>,
    /// Optional . True , if privacy mode is disabled for the bot. Returned only in getMe .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_read_all_group_messages: Option<bool>,
    /// Optional . True , if the bot supports guest queries from chats it is not a member of. Returned
    /// only in getMe .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supports_guest_queries: Option<bool>,
    /// Optional . True , if the bot supports inline queries. Returned only in getMe .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supports_inline_queries: Option<bool>,
    /// Optional . True , if the bot can be connected to a user account to manage it. Returned only in
    /// getMe .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_connect_to_business: Option<bool>,
    /// Optional . True , if the bot has a main Web App. Returned only in getMe .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_main_web_app: Option<bool>,
    /// Optional . True , if the bot has forum topic mode enabled in private chats. Returned only in getMe
    /// .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_topics_enabled: Option<bool>,
    /// Optional . True , if the bot allows users to create and delete topics in private chats. Returned
    /// only in getMe .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allows_users_to_create_topics: Option<bool>,
    /// Optional . True , if other bots can be created to be controlled by the bot. Returned only in getMe
    /// .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_bots: Option<bool>,
    /// Optional . True , if the bot supports join request queries and can be assigned to process them.
    /// Returned only in getMe .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supports_join_request_queries: Option<bool>,
}

/// `UserChatBoosts` — see the [official definition](https://core.telegram.org/bots/api#userchatboosts).
/// This object represents a list of boosts added to a chat by a user.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserChatBoosts {
    /// The list of boosts added to the chat by the user
    pub boosts: Vec<ChatBoost>,
}

/// `UserProfileAudios` — see the [official definition](https://core.telegram.org/bots/api#userprofileaudios).
/// This object represents the audios displayed on a user's profile.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserProfileAudios {
    /// Total number of profile audios for the target user
    pub total_count: i64,
    /// Requested profile audios
    pub audios: Vec<Audio>,
}

/// `UserProfilePhotos` — see the [official definition](https://core.telegram.org/bots/api#userprofilephotos).
/// This object represent a user's profile pictures.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserProfilePhotos {
    /// Total number of profile pictures the target user has
    pub total_count: i64,
    /// Requested profile pictures (in up to 4 sizes each)
    pub photos: Vec<Vec<PhotoSize>>,
}

/// `UserRating` — see the [official definition](https://core.telegram.org/bots/api#userrating).
/// This object describes the rating of a user based on their Telegram Star spendings.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserRating {
    /// Current level of the user, indicating their reliability when purchasing digital goods and
    /// services. A higher level suggests a more trustworthy customer; a negative level is likely reason
    /// for concern.
    pub level: i64,
    /// Numerical value of the user's rating; the higher the rating, the better
    pub rating: i64,
    /// The rating value required to get the current level
    pub current_level_rating: i64,
    /// Optional . The rating value required to get to the next level; omitted if the maximum level was
    /// reached
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_level_rating: Option<i64>,
}

/// `UsersShared` — see the [official definition](https://core.telegram.org/bots/api#usersshared).
/// This object contains information about the users whose identifiers were shared with the bot using
/// a KeyboardButtonRequestUsers button.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UsersShared {
    /// Identifier of the request
    pub request_id: i64,
    /// Information about users shared with the bot
    pub users: Vec<SharedUser>,
}

/// `Venue` — see the [official definition](https://core.telegram.org/bots/api#venue).
/// This object represents a venue.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Venue {
    /// Venue location. Can't be a live location.
    pub location: Location,
    /// Name of the venue
    pub title: String,
    /// Address of the venue
    pub address: String,
    /// Optional . Foursquare identifier of the venue
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_id: Option<String>,
    /// Optional . Foursquare type of the venue. (For example, “arts_entertainment/default”,
    /// “arts_entertainment/aquarium” or “food/icecream”.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_type: Option<String>,
    /// Optional . Google Places identifier of the venue
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_id: Option<String>,
    /// Optional . Google Places type of the venue. (See supported types .)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_type: Option<String>,
}

/// `Video` — see the [official definition](https://core.telegram.org/bots/api#video).
/// This object represents a video file.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Video {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different
    /// bots. Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Video width as defined by the sender
    pub width: i64,
    /// Video height as defined by the sender
    pub height: i64,
    /// Duration of the video in seconds as defined by the sender
    pub duration: i64,
    /// Optional . Video thumbnail
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<PhotoSize>,
    /// Optional . Available sizes of the cover of the video in the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<Vec<PhotoSize>>,
    /// Optional . Timestamp in seconds from which the video will play in the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_timestamp: Option<i64>,
    /// Optional . List of available qualities of the video
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qualities: Option<Vec<VideoQuality>>,
    /// Optional . Original filename as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// Optional . MIME type of the file as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// Optional . File size in bytes. It can be bigger than 2^31 and some programming languages may have
    /// difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed
    /// 64-bit integer or double-precision float type are safe for storing this value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}

/// `VideoChatEnded` — see the [official definition](https://core.telegram.org/bots/api#videochatended).
/// This object represents a service message about a video chat ended in the chat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoChatEnded {
    /// Video chat duration in seconds
    pub duration: i64,
}

/// `VideoChatParticipantsInvited` — see the [official definition](https://core.telegram.org/bots/api#videochatparticipantsinvited).
/// This object represents a service message about new members invited to a video chat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoChatParticipantsInvited {
    /// New members that were invited to the video chat
    pub users: Vec<User>,
}

/// `VideoChatScheduled` — see the [official definition](https://core.telegram.org/bots/api#videochatscheduled).
/// This object represents a service message about a video chat scheduled in the chat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoChatScheduled {
    /// Point in time (Unix timestamp) when the video chat is supposed to be started by a chat
    /// administrator
    pub start_date: i64,
}

/// `VideoChatStarted` — see the [official definition](https://core.telegram.org/bots/api#videochatstarted).
/// This object represents a service message about a video chat started in the chat. Currently holds
/// no information.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoChatStarted {}

/// `VideoNote` — see the [official definition](https://core.telegram.org/bots/api#videonote).
/// This object represents a video message .
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoNote {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different
    /// bots. Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Video width and height (diameter of the video message) as defined by the sender
    pub length: i64,
    /// Duration of the video in seconds as defined by the sender
    pub duration: i64,
    /// Optional . Video thumbnail
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<PhotoSize>,
    /// Optional . File size in bytes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}

/// `VideoQuality` — see the [official definition](https://core.telegram.org/bots/api#videoquality).
/// This object represents a video file of a specific quality.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoQuality {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different
    /// bots. Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Video width
    pub width: i64,
    /// Video height
    pub height: i64,
    /// Codec that was used to encode the video, for example, “h264”, “h265”, or “av01”
    pub codec: String,
    /// Optional . File size in bytes. It can be bigger than 2^31 and some programming languages may have
    /// difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed
    /// 64-bit integer or double-precision float type are safe for storing this value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}

/// `Voice` — see the [official definition](https://core.telegram.org/bots/api#voice).
/// This object represents a voice note.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Voice {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different
    /// bots. Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Duration of the audio in seconds as defined by the sender
    pub duration: i64,
    /// Optional . MIME type of the file as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// Optional . File size in bytes. It can be bigger than 2^31 and some programming languages may have
    /// difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed
    /// 64-bit integer or double-precision float type are safe for storing this value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}

/// `WebAppData` — see the [official definition](https://core.telegram.org/bots/api#webappdata).
/// Describes data sent from a Web App to the bot.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WebAppData {
    /// The data. Be aware that a bad client can send arbitrary data in this field.
    pub data: String,
    /// Text of the web_app keyboard button from which the Web App was opened. Be aware that a bad client
    /// can send arbitrary data in this field.
    pub button_text: String,
}

/// `WebAppInfo` — see the [official definition](https://core.telegram.org/bots/api#webappinfo).
/// Describes a Web App .
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WebAppInfo {
    /// An HTTPS URL of a Web App to be opened with additional data as specified in Initializing Web Apps
    pub url: String,
}

/// `WebhookInfo` — see the [official definition](https://core.telegram.org/bots/api#webhookinfo).
/// Describes the current status of a webhook.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookInfo {
    /// Webhook URL, may be empty if webhook is not set up
    pub url: String,
    /// True , if a custom certificate was provided for webhook certificate checks
    pub has_custom_certificate: bool,
    /// Number of updates awaiting delivery
    pub pending_update_count: i64,
    /// Optional . Currently used webhook IP address
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// Optional . Unix time for the most recent error that happened when trying to deliver an update via
    /// webhook
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error_date: Option<i64>,
    /// Optional . Error message in human-readable format for the most recent error that happened when
    /// trying to deliver an update via webhook
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error_message: Option<String>,
    /// Optional . Unix time of the most recent error that happened when trying to synchronize available
    /// updates with Telegram datacenters
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_synchronization_error_date: Option<i64>,
    /// Optional . The maximum allowed number of simultaneous HTTPS connections to the webhook for update
    /// delivery
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_connections: Option<i64>,
    /// Optional . A list of update types the bot is subscribed to. Defaults to all update types except
    /// chat_member , message_reaction , and message_reaction_count .
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_updates: Option<Vec<String>>,
}

/// `WriteAccessAllowed` — see the [official definition](https://core.telegram.org/bots/api#writeaccessallowed).
/// This object represents a service message about a user allowing a bot to write messages after
/// adding it to the attachment menu, launching a Web App from a link, or accepting an explicit
/// request from a Web App sent by the method requestWriteAccess .
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WriteAccessAllowed {
    /// Optional . True , if the access was granted after the user accepted an explicit request from a Web
    /// App sent by the method requestWriteAccess
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_request: Option<bool>,
    /// Optional . Name of the Web App, if the access was granted when the Web App was launched from a
    /// link
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_app_name: Option<String>,
    /// Optional . True , if the access was granted when the bot was added to the attachment or side menu
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_attachment_menu: Option<bool>,
}
