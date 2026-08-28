//! File input union: pass-through references or raw bytes for upload.

use serde::{Serialize, Serializer};

/// Contents usable wherever the Bot API accepts a file to send.
///
/// Mirrors Go's `FileInput` helpers:
/// * [`InputFile::file_id`] / `url` are forwarded verbatim as strings;
/// * [`InputFile::Bytes`] will be serialized to a multipart field by the
///   request layer (planned alongside generated multipart methods).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputFile {
    /// A previously uploaded `file_id` known to Telegram.
    FileId(String),
    /// An HTTPS URL Telegram should fetch itself.
    Url(String),
    /// Raw bytes uploaded with the request.
    Bytes { filename: String, data: Vec<u8> },
}

impl Serialize for InputFile {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            InputFile::FileId(id) => serializer.serialize_str(id),
            InputFile::Url(url) => serializer.serialize_str(url),
            InputFile::Bytes { .. } => Err(serde::ser::Error::custom(
                "InputFile::Bytes must be sent through a multipart-capable transport",
            )),
        }
    }
}

impl InputFile {
    pub fn file_id(id: impl Into<String>) -> Self {
        InputFile::FileId(id.into())
    }

    pub fn url(url: impl Into<String>) -> Self {
        InputFile::Url(url.into())
    }

    pub fn bytes(filename: impl Into<String>, data: impl Into<Vec<u8>>) -> Self {
        InputFile::Bytes {
            filename: filename.into(),
            data: data.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn references_serialize_as_plain_strings() {
        assert_eq!(
            serde_json::to_value(InputFile::file_id("AgADBQAD")).unwrap(),
            serde_json::json!("AgADBQAD")
        );
        assert_eq!(
            serde_json::to_value(InputFile::url("https://example.com/x.png")).unwrap(),
            serde_json::json!("https://example.com/x.png")
        );
    }

    #[test]
    fn raw_bytes_refuse_json_serialization() {
        let err = serde_json::to_value(InputFile::bytes("x.png", vec![1, 2, 3])).unwrap_err();
        assert!(err.to_string().contains("multipart"));
    }
}
