//! Dependency-free RFC 7578 `multipart/form-data` representation and encoder.
//!
//! Keeping multipart framing in `tgbot-rs` core (with file buffers behind
//! `Arc<[u8]>`) keeps [`crate::transport::Call`] `Clone`, `PartialEq`, and
//! retryable even when the optional `http` feature is disabled.

use std::sync::Arc;

/// One binary file part in a [`MultipartForm`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MultipartFile {
    /// Form field name: either the top-level parameter name (e.g. `"document"`,
    /// `"photo"`, `"certificate"`) or a generated `"file_N"` referenced via
    /// `"attach://file_N"` inside a JSON field.
    pub part_name: String,
    /// File name reported in `Content-Disposition`.
    pub filename: String,
    /// MIME type sent in the part's `Content-Type` header.
    pub content_type: String,
    /// Shared payload bytes (`O(1)` clone across middleware / retry attempts).
    pub data: Arc<[u8]>,
}

/// Complete `multipart/form-data` payload for a Bot API invocation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MultipartForm {
    /// Text or JSON-serialized non-file form fields `(name, value)`.
    pub fields: Vec<(String, String)>,
    /// Uploaded binary file parts.
    pub files: Vec<MultipartFile>,
}

impl MultipartForm {
    /// Pick a collision-free boundary and encode the complete multipart body,
    /// returning `(content_type_header_value, wire_bytes)`.
    pub fn encode(&self) -> (String, Vec<u8>) {
        let boundary = self.choose_boundary();
        let body = self.encode_with_boundary(&boundary);
        let content_type = format!("multipart/form-data; boundary={boundary}");
        (content_type, body)
    }

    /// Encode this form using an explicit `boundary` string.
    pub fn encode_with_boundary(&self, boundary: &str) -> Vec<u8> {
        let approx_bytes: usize = self
            .fields
            .iter()
            .map(|(k, v)| k.len() + v.len() + 96)
            .sum::<usize>()
            + self
                .files
                .iter()
                .map(|f| f.part_name.len() + f.filename.len() + f.data.len() + 160)
                .sum::<usize>()
            + boundary.len()
            + 16;

        let mut out = Vec::with_capacity(approx_bytes);
        for (name, value) in &self.fields {
            out.extend_from_slice(b"--");
            out.extend_from_slice(boundary.as_bytes());
            out.extend_from_slice(b"\r\nContent-Disposition: form-data; name=\"");
            push_escaped_header_param(&mut out, name);
            out.extend_from_slice(b"\"\r\n\r\n");
            out.extend_from_slice(value.as_bytes());
            out.extend_from_slice(b"\r\n");
        }

        for file in &self.files {
            out.extend_from_slice(b"--");
            out.extend_from_slice(boundary.as_bytes());
            out.extend_from_slice(b"\r\nContent-Disposition: form-data; name=\"");
            push_escaped_header_param(&mut out, &file.part_name);
            out.extend_from_slice(b"\"; filename=\"");
            push_escaped_header_param(&mut out, &file.filename);
            out.extend_from_slice(b"\"\r\nContent-Type: ");
            out.extend_from_slice(sanitize_header_line(&file.content_type).as_bytes());
            out.extend_from_slice(b"\r\n\r\n");
            out.extend_from_slice(&file.data);
            out.extend_from_slice(b"\r\n");
        }

        out.extend_from_slice(b"--");
        out.extend_from_slice(boundary.as_bytes());
        out.extend_from_slice(b"--\r\n");
        out
    }

    /// Deterministic boundary guaranteed not to appear inside any field or file payload.
    fn choose_boundary(&self) -> String {
        // FNV-1a mix over lengths and filenames gives a distinct initial seed,
        // followed by an exact substring scan guaranteeing zero payload collision.
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for (k, v) in &self.fields {
            for b in k.bytes().chain(v.bytes()) {
                hash ^= u64::from(b);
                hash = hash.wrapping_mul(0x0100_0000_01b3);
            }
        }
        for f in &self.files {
            for b in f.filename.bytes() {
                hash ^= u64::from(b);
                hash = hash.wrapping_mul(0x0100_0000_01b3);
            }
            hash ^= f.data.len() as u64;
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }

        let mut counter: u64 = 0;
        loop {
            let candidate = if counter == 0 {
                format!("------------------------tgbotrs{hash:016x}")
            } else {
                format!("------------------------tgbotrs{hash:016x}_{counter}")
            };
            let needle = candidate.as_bytes();
            let collides = self.fields.iter().any(|(k, v)| {
                contains_subslice(k.as_bytes(), needle) || contains_subslice(v.as_bytes(), needle)
            }) || self.files.iter().any(|f| {
                contains_subslice(&f.data, needle)
                    || contains_subslice(f.filename.as_bytes(), needle)
            });
            if !collides {
                return candidate;
            }
            counter += 1;
        }
    }
}

fn contains_subslice(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty()
        && haystack.len() >= needle.len()
        && haystack.windows(needle.len()).any(|w| w == needle)
}

fn push_escaped_header_param(out: &mut Vec<u8>, raw: &str) {
    for ch in raw.chars() {
        match ch {
            '\r' | '\n' => out.push(b' '),
            '"' => out.extend_from_slice(b"\\\""),
            '\\' => out.extend_from_slice(b"\\\\"),
            _ => {
                let mut buf = [0u8; 4];
                out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
            }
        }
    }
}

fn sanitize_header_line(raw: &str) -> String {
    raw.chars().filter(|c| !matches!(c, '\r' | '\n')).collect()
}

/// Infer a common MIME type from `filename`'s extension, defaulting to
/// `application/octet-stream`.
pub(crate) fn infer_mime_type(filename: &str) -> &'static str {
    let ext = filename.rsplit_once('.').map(|(_, ext)| ext).unwrap_or("");
    if ext.eq_ignore_ascii_case("png") {
        "image/png"
    } else if ext.eq_ignore_ascii_case("jpg") || ext.eq_ignore_ascii_case("jpeg") {
        "image/jpeg"
    } else if ext.eq_ignore_ascii_case("webp") {
        "image/webp"
    } else if ext.eq_ignore_ascii_case("gif") {
        "image/gif"
    } else if ext.eq_ignore_ascii_case("mp4") {
        "video/mp4"
    } else if ext.eq_ignore_ascii_case("webm") {
        "video/webm"
    } else if ext.eq_ignore_ascii_case("mp3") {
        "audio/mpeg"
    } else if ext.eq_ignore_ascii_case("ogg")
        || ext.eq_ignore_ascii_case("oga")
        || ext.eq_ignore_ascii_case("opus")
    {
        "audio/ogg"
    } else if ext.eq_ignore_ascii_case("wav") {
        "audio/wav"
    } else if ext.eq_ignore_ascii_case("pdf") {
        "application/pdf"
    } else if ext.eq_ignore_ascii_case("json") {
        "application/json"
    } else if ext.eq_ignore_ascii_case("txt") {
        "text/plain; charset=utf-8"
    } else if ext.eq_ignore_ascii_case("tgs") || ext.eq_ignore_ascii_case("gz") {
        "application/gzip"
    } else if ext.eq_ignore_ascii_case("pem") || ext.eq_ignore_ascii_case("crt") {
        "application/x-pem-file"
    } else {
        "application/octet-stream"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundary_avoids_payload_collisions_and_escapes_filenames() {
        let fake_boundary = b"------------------------tgbotrs";
        let form = MultipartForm {
            fields: vec![("chat_id".into(), "123".into())],
            files: vec![MultipartFile {
                part_name: "document".into(),
                filename: "qu\"ote\nfile.png".into(),
                content_type: infer_mime_type("file.png").into(),
                data: Arc::from(fake_boundary.as_slice()),
            }],
        };
        let (ct, body) = form.encode();
        assert!(ct.starts_with("multipart/form-data; boundary="));
        let rendered = String::from_utf8_lossy(&body);
        assert!(rendered.contains("filename=\"qu\\\"ote file.png\""));
        assert!(rendered.contains("Content-Type: image/png\r\n\r\n"));
    }
}
