//! Length-prefixed binary wire framing for OmniLink streams and control messages.

use crate::error::ProtoError;

/// Current OmniLink wire protocol major version.
pub const PROTOCOL_VERSION: u8 = 1;

/// Fixed wire header size in bytes: `ver(1) | type(1) | len(u32 BE)`.
pub const FRAME_HEADER_LEN: usize = 6;

/// Default maximum payload length in bytes for control frames (1 MiB).
pub const MAX_CONTROL_FRAME: usize = 1024 * 1024;

/// Logical channel identifier encoded in each frame header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum FrameType {
    /// Reliable control stream (pairing, permissions, status, ping).
    Control = 1,
    /// Reliable ordered input stream (normalized keyboard and mouse events).
    Input = 2,
    /// Video channel (keyframes on stream, dependent frames on datagrams).
    Video = 3,
    /// Reliable file transfer stream (chunked with hash verification and resume).
    File = 4,
    /// Reliable clipboard synchronization stream.
    Clipboard = 5,
    /// Loss-tolerant audio channel (datagrams).
    Audio = 6,
    /// Reliable bulk background stream (logs, thumbnails).
    Bulk = 7,
}

impl TryFrom<u8> for FrameType {
    type Error = ProtoError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Control),
            2 => Ok(Self::Input),
            3 => Ok(Self::Video),
            4 => Ok(Self::File),
            5 => Ok(Self::Clipboard),
            6 => Ok(Self::Audio),
            7 => Ok(Self::Bulk),
            other => Err(ProtoError::BadType(other)),
        }
    }
}

impl From<FrameType> for u8 {
    fn from(kind: FrameType) -> Self {
        kind as u8
    }
}

/// Decoded or outbound OmniLink wire frame.
///
/// Wire layout: `ver(1) | type(1) | len(u32 BE) | payload(len bytes)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// Protocol version byte.
    pub ver: u8,
    /// Logical frame / channel type.
    pub kind: FrameType,
    /// Raw payload bytes.
    pub payload: Vec<u8>,
}

impl Frame {
    /// Constructs a new frame using [`PROTOCOL_VERSION`].
    #[must_use]
    pub fn new(kind: FrameType, payload: Vec<u8>) -> Self {
        Self {
            ver: PROTOCOL_VERSION,
            kind,
            payload,
        }
    }

    /// Serializes this frame onto the wire enforcing [`MAX_CONTROL_FRAME`].
    pub fn encode(&self) -> Result<Vec<u8>, ProtoError> {
        self.encode_with_limit(MAX_CONTROL_FRAME)
    }

    /// Serializes this frame onto the wire, enforcing `self.ver == PROTOCOL_VERSION`
    /// and a caller-provided maximum payload length `max_len`.
    pub fn encode_with_limit(&self, max_len: usize) -> Result<Vec<u8>, ProtoError> {
        if self.ver != PROTOCOL_VERSION {
            return Err(ProtoError::BadVersion {
                expected: PROTOCOL_VERSION,
                got: self.ver,
            });
        }

        let payload_len = self.payload.len();
        if payload_len > max_len {
            return Err(ProtoError::TooLarge {
                len: payload_len,
                max: max_len,
            });
        }

        let wire_len = u32::try_from(payload_len).map_err(|_| ProtoError::TooLarge {
            len: payload_len,
            max: max_len.min(u32::MAX as usize),
        })?;

        let total_len = FRAME_HEADER_LEN
            .checked_add(payload_len)
            .ok_or(ProtoError::TooLarge {
                len: payload_len,
                max: max_len,
            })?;

        let mut out = Vec::with_capacity(total_len);
        out.push(self.ver);
        out.push(u8::from(self.kind));
        out.extend_from_slice(&wire_len.to_be_bytes());
        out.extend_from_slice(&self.payload);
        Ok(out)
    }

    /// Decodes a single frame from the start of `buf`, returning `(frame, bytes_consumed)`.
    ///
    /// Header fields (`ver`, `type`, and `len <= max_len`) are validated before checking
    /// payload completeness or copying payload bytes, preventing oversized allocations.
    pub fn decode_prefix(buf: &[u8], max_len: usize) -> Result<(Self, usize), ProtoError> {
        let header: &[u8; FRAME_HEADER_LEN] = buf
            .get(..FRAME_HEADER_LEN)
            .and_then(|slice| slice.try_into().ok())
            .ok_or(ProtoError::Truncated {
                expected: FRAME_HEADER_LEN,
                actual: buf.len(),
            })?;

        let ver = header[0];
        if ver != PROTOCOL_VERSION {
            return Err(ProtoError::BadVersion {
                expected: PROTOCOL_VERSION,
                got: ver,
            });
        }

        let kind = FrameType::try_from(header[1])?;

        let len_u32 = u32::from_be_bytes([header[2], header[3], header[4], header[5]]);
        let len = usize::try_from(len_u32).map_err(|_| ProtoError::TooLarge {
            len: usize::MAX,
            max: max_len,
        })?;

        // Check declared length against `max_len` before inspecting payload bytes or allocating.
        if len > max_len {
            return Err(ProtoError::TooLarge { len, max: max_len });
        }

        let total = FRAME_HEADER_LEN
            .checked_add(len)
            .ok_or(ProtoError::TooLarge { len, max: max_len })?;

        let payload_slice = buf
            .get(FRAME_HEADER_LEN..total)
            .ok_or(ProtoError::Truncated {
                expected: total,
                actual: buf.len(),
            })?;

        Ok((
            Self {
                ver,
                kind,
                payload: payload_slice.to_vec(),
            },
            total,
        ))
    }

    /// Decodes exactly one frame from `buf` under `max_len`, rejecting any trailing bytes.
    pub fn decode_with_limit(buf: &[u8], max_len: usize) -> Result<Self, ProtoError> {
        let (frame, consumed) = Self::decode_prefix(buf, max_len)?;
        if consumed < buf.len() {
            return Err(ProtoError::TrailingBytes {
                extra: buf.len() - consumed,
            });
        }
        Ok(frame)
    }

    /// Decodes exactly one frame from `buf` enforcing [`MAX_CONTROL_FRAME`].
    pub fn decode(buf: &[u8]) -> Result<Self, ProtoError> {
        Self::decode_with_limit(buf, MAX_CONTROL_FRAME)
    }
}
