//! Error types returned by OmniLink frame and control-message codecs.

/// Errors produced when validating, encoding, or decoding OmniLink wire frames and protobuf payloads.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProtoError {
    /// Wire header contained an unsupported protocol version byte.
    #[error("unsupported protocol version: expected {expected}, got {got}")]
    BadVersion {
        /// Protocol version required by this implementation.
        expected: u8,
        /// Protocol version found in the wire header.
        got: u8,
    },

    /// Wire header contained an unrecognized frame type byte, or a decoder received an unexpected frame type.
    #[error("invalid frame type: {0}")]
    BadType(u8),

    /// Payload length exceeds the configured maximum or cannot be represented on the wire.
    #[error("frame payload too large: {len} bytes (max {max})")]
    TooLarge {
        /// Actual or declared payload length in bytes.
        len: usize,
        /// Maximum allowed payload length in bytes.
        max: usize,
    },

    /// Buffer ended before the complete wire header or declared payload was available.
    #[error("truncated frame: expected at least {expected} bytes, got {actual}")]
    Truncated {
        /// Minimum byte length required to parse the header or full frame.
        expected: usize,
        /// Actual byte length supplied by the caller.
        actual: usize,
    },

    /// Single-frame decode encountered extra unconsumed bytes after the frame payload.
    #[error("trailing bytes after frame: {extra} extra bytes")]
    TrailingBytes {
        /// Number of unconsumed bytes remaining after the decoded frame.
        extra: usize,
    },

    /// Protobuf payload failed validation or decoding.
    #[error("failed to decode protobuf message: {0}")]
    DecodeMessage(#[from] prost::DecodeError),
}
