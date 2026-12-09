//! File input union: pass-through references or raw bytes for multipart upload.

use std::cell::RefCell;
use std::sync::Arc;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Internal NUL-prefixed sentinel emitted during `Call::new` so top-level and
/// nested `InputFile::Bytes` values can never collide with user text strings.
pub(crate) const UPLOAD_SENTINEL_PREFIX: &str = "attach://\x00tgbot_";

#[derive(Clone, Debug)]
pub(crate) struct CollectedUpload {
    pub filename: String,
    pub content_type: Option<String>,
    pub data: Arc<[u8]>,
}

thread_local! {
    static ACTIVE_COLLECTOR: RefCell<Option<Vec<CollectedUpload>>> = const { RefCell::new(None) };
}

/// Run `f` with a thread-local upload collector active, returning the result
/// alongside any `InputFile::Bytes` payloads encountered during serialization.
pub(crate) fn collect_uploads<T, E>(
    f: impl FnOnce() -> Result<T, E>,
) -> Result<(T, Vec<CollectedUpload>), E> {
    struct ResetGuard(Option<Vec<CollectedUpload>>);
    impl Drop for ResetGuard {
        fn drop(&mut self) {
            let prev = self.0.take();
            ACTIVE_COLLECTOR.with(|slot| {
                *slot.borrow_mut() = prev;
            });
        }
    }

    let previous = ACTIVE_COLLECTOR.with(|slot| slot.borrow_mut().replace(Vec::new()));
    let _guard = ResetGuard(previous);

    let out = f()?;
    let collected = ACTIVE_COLLECTOR.with(|slot| slot.borrow_mut().take().unwrap_or_default());
    Ok((out, collected))
}

/// Contents usable wherever the Bot API accepts a file to send.
///
/// Mirrors Go's `FileInput` helpers:
/// * [`InputFile::file_id`] / [`InputFile::url`] serialize verbatim as strings;
/// * [`InputFile::Bytes`] automatically switches [`crate::transport::Call::new`]
///   into `multipart/form-data` mode (promoting top-level parameters directly
///   to named file parts and rewriting nested media items to `attach://file_N`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputFile {
    /// A previously uploaded `file_id` (or explicit `attach://` reference) known to Telegram.
    FileId(String),
    /// An HTTP/HTTPS URL Telegram should fetch itself.
    Url(String),
    /// Raw bytes uploaded with the request as `multipart/form-data`.
    Bytes { filename: String, data: Vec<u8> },
}

impl Default for InputFile {
    fn default() -> Self {
        InputFile::FileId(String::new())
    }
}

impl From<String> for InputFile {
    fn from(value: String) -> Self {
        if value.starts_with("https://") || value.starts_with("http://") {
            InputFile::Url(value)
        } else {
            InputFile::FileId(value)
        }
    }
}

impl From<&str> for InputFile {
    fn from(value: &str) -> Self {
        Self::from(value.to_owned())
    }
}

impl Serialize for InputFile {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            InputFile::FileId(id) => serializer.serialize_str(id),
            InputFile::Url(url) => serializer.serialize_str(url),
            InputFile::Bytes { filename, data } => {
                let sentinel = ACTIVE_COLLECTOR.with(|slot| {
                    let mut borrow = slot.borrow_mut();
                    let list = borrow.as_mut()?;
                    let idx = list.len();
                    list.push(CollectedUpload {
                        filename: filename.clone(),
                        content_type: None,
                        data: Arc::from(data.as_slice()),
                    });
                    Some(format!("{UPLOAD_SENTINEL_PREFIX}{idx}"))
                });
                match sentinel {
                    Some(token) => serializer.serialize_str(&token),
                    None => Err(serde::ser::Error::custom(
                        "InputFile::Bytes must be sent through a multipart-capable transport",
                    )),
                }
            }
        }
    }
}

impl<'de> Deserialize<'de> for InputFile {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Ok(InputFile::from(raw))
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
    fn references_serialize_and_deserialize_as_plain_strings() {
        let by_id = InputFile::file_id("AgADBQAD");
        assert_eq!(
            serde_json::to_value(&by_id).unwrap(),
            serde_json::json!("AgADBQAD")
        );
        assert_eq!(
            serde_json::from_value::<InputFile>(serde_json::json!("AgADBQAD")).unwrap(),
            by_id
        );

        let by_url = InputFile::url("https://example.com/x.png");
        assert_eq!(
            serde_json::to_value(&by_url).unwrap(),
            serde_json::json!("https://example.com/x.png")
        );
        assert_eq!(
            serde_json::from_value::<InputFile>(serde_json::json!("https://example.com/x.png"))
                .unwrap(),
            by_url
        );
    }

    #[test]
    fn raw_bytes_refuse_plain_json_serialization_outside_call_collector() {
        let err = serde_json::to_value(InputFile::bytes("x.png", vec![1, 2, 3])).unwrap_err();
        assert!(err.to_string().contains("multipart"));
    }
}
