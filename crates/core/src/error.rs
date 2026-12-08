//! Error type shared by the client, transports, and codecs.

use std::time::Duration;

/// Errors returned by [`crate::Bot`] and its transports.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The request could not be delivered or the remote end failed.
    #[error("transport error: {0}")]
    Transport(String),

    /// Telegram answered with a non-OK envelope (other than rate limiting).
    #[error("telegram api error {code}: {description}")]
    Api { code: i64, description: String },

    /// Telegram asked us to slow down (`response_parameters.retry_after`).
    #[error("rate limited by telegram, retry_after = {retry_after:?}")]
    RateLimited { retry_after: Option<Duration> },

    /// The request parameters could not be encoded as JSON (for example
    /// `InputFile::Bytes` reaching a JSON-only transport).
    #[error("failed to encode request parameters: {0}")]
    Encode(String),

    /// The response body could not be parsed as a Telegram envelope.
    #[error("failed to decode telegram response: {0}")]
    Decode(String),
}

impl Error {
    /// Retry hint extracted from a 429 response, if any.
    pub fn retry_after(&self) -> Option<Duration> {
        match self {
            Error::RateLimited { retry_after } => *retry_after,
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_after_is_extracted_only_from_rate_limit() {
        let limited = Error::RateLimited {
            retry_after: Some(Duration::from_secs(7)),
        };
        assert_eq!(limited.retry_after(), Some(Duration::from_secs(7)));

        let api = Error::Api {
            code: 400,
            description: "chat not found".into(),
        };
        assert_eq!(api.retry_after(), None);
    }

    #[test]
    fn encode_error_is_distinct_from_decode() {
        let err = Error::Encode("InputFile::Bytes must be uploaded as multipart".into());
        assert!(err.to_string().contains("encode request parameters"));
    }
}
