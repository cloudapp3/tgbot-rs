//! Round-trip regression suite for the generated `types` / `methods`
//! modules: golden JSON fixtures shaped like real Bot API replies, decoded
//! and re-encoded through the public SDK surface.

use std::sync::Arc;

use serde_json::json;
use tgbot_rs::chat_id::ChatId;
use tgbot_rs::input_file::InputFile;
use tgbot_rs::methods::{
    AddStickerToSetParams, SendAudioParams, SendDocumentParams, SendMediaGroupParams,
    SendMessageParams, SendVideoParams, SetChatPhotoParams, SetWebhookParams,
    UploadStickerFileParams,
};
use tgbot_rs::transport::{Call, CallBody, FileStream};
use tgbot_rs::types::{
    BotCommandScope, BotCommandScopeDefault, ChatMember, InlineKeyboardMarkup, InlineQueryResult,
    InputMediaAnimationUnion, InputMediaAudioUnion, InputMediaPhoto, InputMediaVoiceNote,
    InputMessageContent, InputRichMessageMedia, InputSticker, MaybeInaccessibleMessage, MenuButton,
    Message, MessageOrBool, PassportElementError, ReplyMarkup, RevenueWithdrawalState,
    TransactionPartner, User,
};
use tgbot_rs::{Bot, Error, Transport};

/// Full-fidelity `Message` reply: entities, a reply chain, a discriminated
/// `pinned_message` union, business metadata.
const MESSAGE_OK_ENVELOPE: &str = r#"{"ok":true,"result":{
  "message_id": 4242,
  "chat": {"id": -1001234567890, "title": "bench", "type": "channel"},
  "date": 1758847200
}}"#;

const MESSAGE_RESULT: &str = r#"{
  "message_id": 4242,
  "message_thread_id": 12,
  "from": {"id": 1, "is_bot": false, "first_name": "Ada", "username": "ada", "language_code": "en"},
  "chat": {"id": -1001234567890, "title": "engine room", "type": "supergroup"},
  "date": 1758847200,
  "text": "check the new deploy pipeline — it cuts cold starts in half",
  "entities": [
    {"offset": 0, "length": 4, "type": "bold"},
    {"offset": 29, "length": 12, "type": "text_link", "url": "https://example.com/ci"}
  ],
  "reply_to_message": {
    "message_id": 4241,
    "from": {"id": 2, "is_bot": false, "first_name": "Lin"},
    "chat": {"id": -1001234567890, "title": "engine room", "type": "supergroup"},
    "date": 1758847100,
    "text": "did you see the numbers?"
  },
  "pinned_message": {
    "message_id": 4200,
    "date": 0,
    "chat": {"id": -1001234567890, "title": "engine room", "type": "supergroup"},
    "text": "readme first"
  },
  "via_bot": {"id": 7, "is_bot": true, "first_name": "ci", "username": "ci_bot"},
  "link_preview_options": {"is_disabled": true},
  "business_connection_id": "bc-1"
}"#;

#[test]
fn message_decodes_nested_structures_and_unions() {
    let message: Message = serde_json::from_str(MESSAGE_RESULT).expect("valid Message");
    assert_eq!(message.message_id, 4242);
    assert_eq!(message.from.as_ref().unwrap().id, 1);
    assert_eq!(message.chat.r#type, "supergroup");

    let entities = message.entities.as_ref().unwrap();
    assert_eq!(entities.len(), 2);
    assert_eq!(entities[1].r#type, "text_link");
    assert_eq!(entities[1].url.as_deref(), Some("https://example.com/ci"));

    let reply = message.reply_to_message.as_deref().expect("boxed reply");
    assert_eq!(reply.message_id, 4241);

    // `pinned_message` decodes through the MaybeInaccessibleMessage union;
    // its `date: 0` routes to the inaccessible variant (see the docs).
    let pinned = message
        .pinned_message
        .as_deref()
        .expect("pinned message union");
    match pinned {
        MaybeInaccessibleMessage::InaccessibleMessage(inner) => {
            assert_eq!(inner.message_id, 4200);
        }
        MaybeInaccessibleMessage::Message(_) => {
            panic!("date=0 must decode as the inaccessible variant")
        }
    }
}

#[test]
fn inaccessible_message_union_decodes_by_shape() {
    let value = json!({
        "message_id": 7,
        "date": 0,
        "chat": {"id": 5, "type": "private"}
    });
    let decoded: MaybeInaccessibleMessage = serde_json::from_value(value).unwrap();
    match decoded {
        MaybeInaccessibleMessage::InaccessibleMessage(inaccessible) => {
            assert_eq!(inaccessible.message_id, 7);
            assert_eq!(inaccessible.date, 0);
        }
        MaybeInaccessibleMessage::Message(_) => panic!("shape must pick the inaccessible variant"),
    }
}

#[test]
fn message_or_bool_union_decodes_both_shapes() {
    let yes: MessageOrBool = serde_json::from_value(json!(true)).unwrap();
    assert!(matches!(yes, MessageOrBool::Boolean(true)));

    let message: MessageOrBool =
        serde_json::from_str(MESSAGE_RESULT).expect("message shape decodes");
    match message {
        MessageOrBool::Message(inner) => assert_eq!(inner.message_id, 4242),
        MessageOrBool::Boolean(_) => panic!("message shape must pick the message variant"),
    }
}

#[test]
fn chat_member_union_discriminates_all_statuses_without_shadowing() {
    let owner: ChatMember = serde_json::from_value(json!({
        "status": "creator",
        "user": {"id": 9, "is_bot": false, "first_name": "Owner"},
        "is_anonymous": false,
        "custom_title": "boss"
    }))
    .unwrap();
    match owner {
        ChatMember::ChatMemberOwner(inner) => {
            assert_eq!(inner.user.id, 9);
            assert_eq!(inner.custom_title.as_deref(), Some("boss"));
        }
        other => panic!("status=creator must decode as owner, got {other:?}"),
    }

    // Previously shadowed by `ChatMemberOwner` (which only required status, user, is_anonymous).
    let admin: ChatMember = serde_json::from_value(json!({
        "status": "administrator",
        "user": {"id": 10, "is_bot": false, "first_name": "Admin"},
        "can_be_edited": true,
        "is_anonymous": false,
        "can_manage_chat": true,
        "can_delete_messages": true,
        "can_manage_video_chats": false,
        "can_restrict_members": true,
        "can_promote_members": false,
        "can_change_info": false,
        "can_invite_users": true,
        "can_post_stories": false,
        "can_edit_stories": false,
        "can_delete_stories": false,
        "can_send_welcome_messages": false
    }))
    .unwrap();
    match admin {
        ChatMember::ChatMemberAdministrator(inner) => {
            assert!(inner.can_delete_messages);
            assert!(inner.can_restrict_members);
        }
        other => panic!("status=administrator must not be shadowed by owner, got {other:?}"),
    }

    // Previously shadowed by `ChatMemberMember` (which only required status, user).
    let left: ChatMember = serde_json::from_value(json!({
        "status": "left",
        "user": {"id": 11, "is_bot": false, "first_name": "Gone"}
    }))
    .unwrap();
    assert!(matches!(left, ChatMember::ChatMemberLeft(_)));

    let banned: ChatMember = serde_json::from_value(json!({
        "status": "kicked",
        "user": {"id": 12, "is_bot": false, "first_name": "Banned"},
        "until_date": 1_900_000_000
    }))
    .unwrap();
    match banned {
        ChatMember::ChatMemberBanned(inner) => assert_eq!(inner.until_date, 1_900_000_000),
        other => panic!("status=kicked must decode as banned, got {other:?}"),
    }
}

#[test]
fn tagged_unions_do_not_shadow_later_variants() {
    // `BotCommandScopeDefault` previously swallowed every scope variant.
    let scope: BotCommandScope = serde_json::from_value(json!({
        "type": "chat",
        "chat_id": "@ops_room"
    }))
    .unwrap();
    match scope {
        BotCommandScope::BotCommandScopeChat(inner) => {
            assert_eq!(inner.chat_id, ChatId::username("ops_room"));
        }
        other => panic!("expected BotCommandScopeChat, got {other:?}"),
    }

    // `MenuButtonCommands` previously swallowed `MenuButtonWebApp`.
    let button: MenuButton = serde_json::from_value(json!({
        "type": "web_app",
        "text": "Launch",
        "web_app": {"url": "https://example.com/app"}
    }))
    .unwrap();
    match button {
        MenuButton::MenuButtonWebApp(inner) => {
            assert_eq!(inner.text, "Launch");
            assert_eq!(inner.web_app.url, "https://example.com/app");
        }
        other => panic!("expected MenuButtonWebApp, got {other:?}"),
    }

    let withdrawal: RevenueWithdrawalState = serde_json::from_value(json!({
        "type": "succeeded",
        "date": 1_760_000_000,
        "url": "https://fragment.com/tx/1"
    }))
    .unwrap();
    match withdrawal {
        RevenueWithdrawalState::RevenueWithdrawalStateSucceeded(inner) => {
            assert_eq!(inner.url, "https://fragment.com/tx/1");
        }
        other => panic!("expected RevenueWithdrawalStateSucceeded, got {other:?}"),
    }

    let partner: TransactionPartner = serde_json::from_value(json!({
        "type": "telegram_api",
        "request_count": 500
    }))
    .unwrap();
    match partner {
        TransactionPartner::TransactionPartnerTelegramApi(inner) => {
            assert_eq!(inner.request_count, 500);
        }
        other => panic!("expected TransactionPartnerTelegramApi, got {other:?}"),
    }

    let passport_err: PassportElementError = serde_json::from_value(json!({
        "source": "reverse_side",
        "type": "driver_license",
        "file_hash": "hash123",
        "message": "blurry scan"
    }))
    .unwrap();
    assert!(matches!(
        passport_err,
        PassportElementError::PassportElementErrorReverseSide(_)
    ));
}

#[test]
fn inline_query_result_disambiguates_shared_type_tags_and_input_message_content_orders_venue_first()
{
    let cached_audio: InlineQueryResult = serde_json::from_value(json!({
        "type": "audio",
        "id": "1",
        "audio_file_id": "CQACAgIAAxkBAAI"
    }))
    .unwrap();
    assert!(matches!(
        cached_audio,
        InlineQueryResult::InlineQueryResultCachedAudio(_)
    ));

    // Includes optional `input_message_content` that previously caused
    // `InlineQueryResultArticle` to shadow `InlineQueryResultAudio`.
    let url_audio: InlineQueryResult = serde_json::from_value(json!({
        "type": "audio",
        "id": "2",
        "audio_url": "https://example.com/a.mp3",
        "title": "Track",
        "input_message_content": {"message_text": "now playing"}
    }))
    .unwrap();
    assert!(matches!(
        url_audio,
        InlineQueryResult::InlineQueryResultAudio(_)
    ));

    // Untagged `InputMessageContent`: `Venue` is a superset of `Location`
    // (`latitude` + `longitude` + `title` + `address`) and must decode first.
    let venue: InputMessageContent = serde_json::from_value(json!({
        "latitude": 37.7749,
        "longitude": -122.4194,
        "title": "Ferry Building",
        "address": "1 Ferry Building, San Francisco"
    }))
    .unwrap();
    assert!(matches!(
        venue,
        InputMessageContent::InputVenueMessageContent(_)
    ));

    let loc: InputMessageContent = serde_json::from_value(json!({
        "latitude": 37.7749,
        "longitude": -122.4194
    }))
    .unwrap();
    assert!(matches!(
        loc,
        InputMessageContent::InputLocationMessageContent(_)
    ));
}

#[test]
fn default_on_tagged_structs_populates_documented_wire_literal() {
    assert_eq!(
        serde_json::to_value(BotCommandScopeDefault::default()).unwrap(),
        json!({"type": "default"})
    );

    let photo = InputMediaPhoto {
        media: "AgACAgIAAxk".into(),
        ..Default::default()
    };
    assert_eq!(
        serde_json::to_value(&photo).unwrap(),
        json!({"type": "photo", "media": "AgACAgIAAxk"})
    );
}

#[test]
fn bare_input_file_methods_use_core_input_file_and_input_media_subsets_stay_distinct() {
    let chat_photo = SetChatPhotoParams::new(ChatId::from(1i64), InputFile::file_id("photo_id"));
    assert_eq!(
        serde_json::to_value(&chat_photo).unwrap(),
        json!({"chat_id": 1, "photo": "photo_id"})
    );

    let webhook = SetWebhookParams::new("https://example.com/tg")
        .certificate(InputFile::file_id("cert_pem_id"));
    assert_eq!(
        serde_json::to_value(&webhook).unwrap(),
        json!({"url": "https://example.com/tg", "certificate": "cert_pem_id"})
    );

    let sticker = UploadStickerFileParams::new(
        42i64,
        InputFile::url("https://example.com/s.webp"),
        "static",
    );
    assert_eq!(
        serde_json::to_value(&sticker).unwrap(),
        json!({"user_id": 42, "sticker": "https://example.com/s.webp", "sticker_format": "static"})
    );

    // `InputRichMessageMedia` preserves `InputMediaVoiceNote` instead of
    // collapsing into the 6-member `InputMedia` union.
    let rich_voice = InputRichMessageMedia {
        id: "clip_1".into(),
        media: InputMediaAnimationUnion::InputMediaVoiceNote(Box::new(InputMediaVoiceNote {
            media: "AwACAgIAAxk".into(),
            ..Default::default()
        })),
    };
    let rich_wire = serde_json::to_value(&rich_voice).unwrap();
    assert_eq!(
        rich_wire,
        json!({"id": "clip_1", "media": {"type": "voice_note", "media": "AwACAgIAAxk"}})
    );
    let rich_decoded: InputRichMessageMedia = serde_json::from_value(rich_wire).unwrap();
    assert_eq!(rich_decoded, rich_voice);

    // `SendMediaGroupParams` uses its dedicated 5-member union.
    let group = SendMediaGroupParams::new(
        ChatId::from(99i64),
        vec![InputMediaAudioUnion::InputMediaPhoto(Box::new(
            InputMediaPhoto {
                media: "AgACAgIAAxk".into(),
                ..Default::default()
            },
        ))],
    );
    assert_eq!(
        serde_json::to_value(&group).unwrap(),
        json!({"chat_id": 99, "media": [{"type": "photo", "media": "AgACAgIAAxk"}]})
    );
}

#[test]
fn send_message_params_encodes_required_fields_only() {
    let params = SendMessageParams::new(ChatId::from(123_456i64), "Hello!");
    assert_eq!(
        serde_json::to_value(&params).unwrap(),
        json!({"chat_id": 123_456, "text": "Hello!"})
    );

    let username = SendMessageParams::new(ChatId::username("@chan"), "ping");
    assert_eq!(
        serde_json::to_value(&username).unwrap()["chat_id"],
        json!("@chan")
    );

    let flagged = SendMessageParams::new(ChatId::from(1i64), "hi").disable_notification(true);
    assert_eq!(
        serde_json::to_value(&flagged).unwrap(),
        json!({"chat_id": 1, "text": "hi", "disable_notification": true})
    );
}

#[test]
fn reply_markup_embeds_into_the_wire_json() {
    let markup: InlineKeyboardMarkup = serde_json::from_value(json!({
        "inline_keyboard": [[{"text": "Open", "url": "https://example.com"}]]
    }))
    .expect("valid markup");
    let params = SendMessageParams::new(ChatId::from(1i64), "pick one")
        .reply_markup(ReplyMarkup::InlineKeyboardMarkup(markup));
    let wire = serde_json::to_value(&params).unwrap();
    assert_eq!(
        wire["reply_markup"]["inline_keyboard"][0][0]["text"],
        json!("Open")
    );
}

// --- Bot::call funnel over a mock transport -------------------------------

struct MockTransport {
    response: &'static str,
    seen: std::sync::Mutex<Vec<Call>>,
}

impl MockTransport {
    fn new(response: &'static str) -> Arc<Self> {
        Arc::new(Self {
            response,
            seen: std::sync::Mutex::new(Vec::new()),
        })
    }

    fn last_call(&self) -> Call {
        self.seen
            .lock()
            .unwrap()
            .last()
            .cloned()
            .expect("transport must have been called")
    }
}

impl Transport for MockTransport {
    fn send(&self, call: &Call) -> tgbot_rs::transport::BoxFuture<'_, Result<String, Error>> {
        self.seen.lock().unwrap().push(call.clone());
        let response = self.response;
        Box::pin(async move { Ok(response.to_owned()) })
    }
}

#[tokio::test]
async fn bot_call_unwraps_envelope_and_names_the_method() {
    let transport = MockTransport::new(
        r#"{"ok":true,"result":{"id":1,"is_bot":true,"first_name":"tester",
             "username":"tester_bot","can_join_groups":false,"can_read_all_group_messages":false,
             "supports_inline_queries":false,"can_connect_to_business":false,
             "has_main_web_app":false}}"#,
    );
    let bot = Bot::with_transport("t", transport.clone());

    let me: User = bot.get_me(&Default::default()).await.unwrap();
    assert_eq!(me.username.as_deref(), Some("tester_bot"));

    let call = transport.last_call();
    assert_eq!(call.method, "getMe");
    assert_eq!(call.body, CallBody::Json(b"{}".to_vec()));
    assert_eq!(call.body_json().unwrap(), json!({}));
}

#[tokio::test]
async fn top_level_bytes_switch_call_to_multipart_with_named_file_parts() {
    let transport = MockTransport::new(MESSAGE_OK_ENVELOPE);
    let bot = Bot::with_transport("t", transport.clone());

    let png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let params = SendDocumentParams::new(
        ChatId::username("@vpshub_bench"),
        InputFile::bytes("bench-card.png", png.clone()),
    )
    .caption("VPSHub Bench #42")
    .disable_content_type_detection(true);

    let msg = bot.send_document(&params).await.unwrap();
    assert_eq!(msg.message_id, 4242);

    let call = transport.last_call();
    assert_eq!(call.method, "sendDocument");
    let form = call.multipart().expect("must promote to multipart");
    assert!(
        form.fields
            .contains(&("chat_id".into(), "@vpshub_bench".into()))
    );
    // Multipart text fields must NOT carry surrounding JSON quotes.
    assert!(
        form.fields
            .contains(&("caption".into(), "VPSHub Bench #42".into()))
    );
    assert!(
        form.fields
            .contains(&("disable_content_type_detection".into(), "true".into()))
    );
    assert_eq!(form.files.len(), 1);
    assert_eq!(form.files[0].part_name, "document");
    assert_eq!(form.files[0].filename, "bench-card.png");
    assert_eq!(form.files[0].content_type, "image/png");
    assert_eq!(&*form.files[0].data, png.as_slice());

    // Multiple top-level file uploads in one call (`video` + `thumbnail` + `cover`).
    let video_params = SendVideoParams::new(
        ChatId::from(7i64),
        InputFile::bytes("clip.mp4", vec![1, 2, 3]),
    )
    .thumbnail(InputFile::bytes("thumb.jpg", vec![4, 5]))
    .cover(InputFile::bytes("cover.webp", vec![6, 7]));
    let video_call = Call::new("sendVideo", &video_params).unwrap();
    let video_form = video_call.multipart().unwrap();
    let part_names: Vec<&str> = video_form
        .files
        .iter()
        .map(|f| f.part_name.as_str())
        .collect();
    assert_eq!(part_names, vec!["video", "thumbnail", "cover"]);
}

#[test]
fn nested_bytes_in_media_group_and_input_sticker_rewrite_to_attach_uris() {
    let group = SendMediaGroupParams::new(
        ChatId::from(100i64),
        vec![
            InputMediaAudioUnion::InputMediaPhoto(Box::new(InputMediaPhoto {
                media: InputFile::bytes("first.png", vec![0xAA, 0xBB]),
                caption: Some("chart 1".into()),
                ..Default::default()
            })),
            InputMediaAudioUnion::InputMediaPhoto(Box::new(InputMediaPhoto {
                media: InputFile::file_id("AgACAgExisting"),
                ..Default::default()
            })),
            InputMediaAudioUnion::InputMediaPhoto(Box::new(InputMediaPhoto {
                media: InputFile::bytes("second.jpg", vec![0xCC, 0xDD]),
                ..Default::default()
            })),
        ],
    );

    let call = Call::new("sendMediaGroup", &group).unwrap();
    let form = call
        .multipart()
        .expect("nested InputFile::Bytes triggers multipart");
    assert_eq!(form.files.len(), 2);
    assert_eq!(form.files[0].part_name, "file_0");
    assert_eq!(form.files[0].filename, "first.png");
    assert_eq!(form.files[0].content_type, "image/png");
    assert_eq!(form.files[1].part_name, "file_1");
    assert_eq!(form.files[1].filename, "second.jpg");
    assert_eq!(form.files[1].content_type, "image/jpeg");

    let (_, media_json) = form.fields.iter().find(|(k, _)| k == "media").unwrap();
    let parsed_media: serde_json::Value = serde_json::from_str(media_json).unwrap();
    assert_eq!(parsed_media[0]["media"], json!("attach://file_0"));
    assert_eq!(parsed_media[0]["caption"], json!("chart 1"));
    assert_eq!(parsed_media[1]["media"], json!("AgACAgExisting"));
    assert_eq!(parsed_media[2]["media"], json!("attach://file_1"));

    // Nested struct (`AddStickerToSetParams` -> `InputSticker.sticker`).
    let sticker_params = AddStickerToSetParams::new(
        42i64,
        "pack_by_bot",
        InputSticker {
            sticker: InputFile::bytes("icon.webp", vec![9, 8, 7]),
            format: "static".into(),
            emoji_list: vec!["🦀".into()],
            ..Default::default()
        },
    );
    let sticker_call = Call::new("addStickerToSet", &sticker_params).unwrap();
    let sticker_form = sticker_call.multipart().unwrap();
    assert_eq!(sticker_form.files.len(), 1);
    assert_eq!(sticker_form.files[0].part_name, "file_0");
    assert_eq!(sticker_form.files[0].content_type, "image/webp");
    let (_, sticker_json) = sticker_form
        .fields
        .iter()
        .find(|(k, _)| k == "sticker")
        .unwrap();
    let parsed_sticker: serde_json::Value = serde_json::from_str(sticker_json).unwrap();
    assert_eq!(parsed_sticker["sticker"], json!("attach://file_0"));

    // Direct JSON-only serialization outside `Call::new` still rejects raw bytes.
    let audio_bytes = SendAudioParams::new(1i64, InputFile::bytes("song.mp3", vec![0xFA, 0xCE]));
    assert!(serde_json::to_value(&audio_bytes).is_err());
}

#[tokio::test]
async fn custom_transport_streams_file_downloads_through_bot() {
    struct DownloadMock;
    impl Transport for DownloadMock {
        fn send(&self, _call: &Call) -> tgbot_rs::transport::BoxFuture<'_, Result<String, Error>> {
            Box::pin(async { Err(Error::Transport("unused".into())) })
        }

        fn download_stream(
            &self,
            file_path: &str,
        ) -> tgbot_rs::transport::BoxFuture<'_, Result<FileStream, Error>> {
            let header = format!("path={file_path}:").into_bytes();
            Box::pin(async move { Ok(FileStream::from_chunks([header, vec![1, 2, 3, 4]])) })
        }
    }

    let bot = Bot::with_transport("t", Arc::new(DownloadMock));
    let data = bot.download_file("documents/bench_42.png").await.unwrap();
    assert_eq!(data, b"path=documents/bench_42.png:");
}

#[tokio::test]
async fn rate_limited_envelope_carries_retry_after_through_the_funnel() {
    let transport = MockTransport::new(
        r#"{"ok":false,"error_code":429,"description":"Too Many Requests",
            "parameters":{"retry_after":3}}"#,
    );
    let bot = Bot::with_transport("t", transport);

    let err = bot
        .send_message(&SendMessageParams::new(ChatId::from(1i64), "hi"))
        .await
        .unwrap_err();
    assert_eq!(err.retry_after(), Some(std::time::Duration::from_secs(3)));
}
