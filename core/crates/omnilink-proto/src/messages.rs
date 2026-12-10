//! Protobuf control-channel messages and typed framing helpers for OmniLink.

use crate::error::ProtoError;
use crate::frame::{Frame, FrameType, MAX_CONTROL_FRAME, PROTOCOL_VERSION};

/// Initial handshake identity announcement exchanged over the control channel.
#[derive(Clone, PartialEq, Eq, ::prost::Message)]
pub struct Hello {
    /// Protocol version advertised by the peer.
    #[prost(uint32, tag = "1")]
    pub version: u32,
    /// Stable truncated SHA-256 public key identifier of the peer device.
    #[prost(string, tag = "2")]
    pub device_id: String,
    /// User-configured friendly device name.
    #[prost(string, tag = "3")]
    pub name: String,
    /// Operating system identifier (`win`, `mac`, `linux`, `android`, `ios`).
    #[prost(string, tag = "4")]
    pub os: String,
    /// SHA-256 fingerprint of the peer's TLS identity certificate.
    #[prost(bytes = "vec", tag = "5")]
    pub cert_fingerprint: Vec<u8>,
    /// Per-handshake random nonce bytes.
    #[prost(bytes = "vec", tag = "6")]
    pub nonce: Vec<u8>,
}

/// Authoritative per-feature, per-direction permission state advertised locally.
///
/// Security invariant: a remote peer must never be allowed to enable (`enabled = true`)
/// a permission on the receiving device.
#[derive(Clone, PartialEq, Eq, ::prost::Message)]
pub struct PermissionState {
    /// Feature name (for example `"input"`, `"screen_view"`, `"file_receive"`).
    #[prost(string, tag = "1")]
    pub feature: String,
    /// Permission direction (`"out"` or `"in"`).
    #[prost(string, tag = "2")]
    pub direction: String,
    /// Whether the permission is currently enabled.
    #[prost(bool, tag = "3")]
    pub enabled: bool,
}

/// Peer-initiated request asking the local user to grant a permission via local consent UI.
#[derive(Clone, PartialEq, Eq, ::prost::Message)]
pub struct PermissionRequest {
    /// Requested feature name.
    #[prost(string, tag = "1")]
    pub feature: String,
    /// Requested direction (`"out"` or `"in"`).
    #[prost(string, tag = "2")]
    pub direction: String,
    /// Human-readable reason shown in the local consent prompt.
    #[prost(string, tag = "3")]
    pub reason: String,
}

/// Peer-initiated revocation of a permission; always accepted immediately.
#[derive(Clone, PartialEq, Eq, ::prost::Message)]
pub struct PermissionRevoke {
    /// Revoked feature name.
    #[prost(string, tag = "1")]
    pub feature: String,
    /// Revoked direction (`"out"` or `"in"`).
    #[prost(string, tag = "2")]
    pub direction: String,
}

/// Encodes a protobuf control message into a [`Frame`] of type [`FrameType::Control`].
///
/// Rejects messages whose encoded length exceeds [`MAX_CONTROL_FRAME`] before allocation.
pub fn encode_control_message<M: prost::Message>(msg: &M) -> Result<Frame, ProtoError> {
    let encoded_len = msg.encoded_len();
    if encoded_len > MAX_CONTROL_FRAME {
        return Err(ProtoError::TooLarge {
            len: encoded_len,
            max: MAX_CONTROL_FRAME,
        });
    }
    let payload = msg.encode_to_vec();
    Ok(Frame::new(FrameType::Control, payload))
}

/// Decodes a protobuf control message from a [`Frame`], enforcing version, [`FrameType::Control`],
/// and [`MAX_CONTROL_FRAME`].
pub fn decode_control_message<M: prost::Message + Default>(frame: &Frame) -> Result<M, ProtoError> {
    if frame.ver != PROTOCOL_VERSION {
        return Err(ProtoError::BadVersion {
            expected: PROTOCOL_VERSION,
            got: frame.ver,
        });
    }
    if frame.kind != FrameType::Control {
        return Err(ProtoError::BadType(u8::from(frame.kind)));
    }
    if frame.payload.len() > MAX_CONTROL_FRAME {
        return Err(ProtoError::TooLarge {
            len: frame.payload.len(),
            max: MAX_CONTROL_FRAME,
        });
    }
    Ok(M::decode(frame.payload.as_slice())?)
}
