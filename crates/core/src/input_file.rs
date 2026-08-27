//! File input union: pass-through references or raw bytes for upload.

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
