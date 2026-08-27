//! Chat identifier union: numeric ID or `@username`.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Telegram identifies chats either by integer id or by public `@username`.
///
/// Accepts `i64`/`u64` or string inputs when decoding server payloads, so
/// generated types can use this single type wherever the docs say
/// `Integer or String`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ChatId {
    Id(i64),
    Username(String),
}

impl ChatId {
    pub fn from_raw(raw: i64) -> Self {
        ChatId::Id(raw)
    }

    pub fn username(name: impl Into<String>) -> Self {
        let name = name.into();
        // Normalize optional leading '@' so lookups stay consistent.
        match name.strip_prefix('@') {
            Some(rest) => ChatId::Username(rest.to_owned()),
            None => ChatId::Username(name),
        }
    }
}

impl From<i64> for ChatId {
    fn from(value: i64) -> Self {
        ChatId::Id(value)
    }
}

impl Serialize for ChatId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            ChatId::Id(id) => serializer.serialize_i64(*id),
            ChatId::Username(name) => serializer.serialize_str(&format!("@{name}")),
        }
    }
}

impl<'de> Deserialize<'de> for ChatId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;

        impl serde::de::Visitor<'_> for Visitor {
            type Value = ChatId;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("integer chat id or @username string")
            }

            fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Self::Value, E> {
                Ok(ChatId::Id(v))
            }

            fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Self::Value, E> {
                Ok(ChatId::Id(v as i64))
            }

            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                Ok(ChatId::username(v))
            }
        }

        deserializer.deserialize_any(Visitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_as_integer_or_string() {
        assert_eq!(
            serde_json::to_value(ChatId::Id(7)).unwrap(),
            serde_json::json!(7)
        );
        assert_eq!(
            serde_json::to_value(ChatId::username("@chan")).unwrap(),
            serde_json::json!("@chan")
        );
    }

    #[test]
    fn decodes_both_shapes() {
        let int: ChatId = serde_json::from_value(serde_json::json!(7)).unwrap();
        assert_eq!(int, ChatId::Id(7));

        let text: ChatId = serde_json::from_value(serde_json::json!("@chan")).unwrap();
        assert_eq!(text, ChatId::username("chan"));
    }
}
