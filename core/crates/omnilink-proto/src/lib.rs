//! OmniLink wire protocol crate: versioned binary framing and protobuf control messages.
//!
//! This crate performs pure, bounds-checked serialization and deserialization with zero I/O
//! and `#![forbid(unsafe_code)]`. All untrusted network inputs are validated fail-closed:
//! header version, frame type, and payload bounds are verified before allocating or copying
//! payload bytes.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod error;
mod frame;
mod messages;

pub use crate::error::ProtoError;
pub use crate::frame::{Frame, FrameType, FRAME_HEADER_LEN, MAX_CONTROL_FRAME, PROTOCOL_VERSION};
pub use crate::messages::{
    decode_control_message, encode_control_message, Hello, PermissionRequest, PermissionRevoke,
    PermissionState,
};

#[cfg(test)]
mod tests {
    use prost::Message as _;

    use super::*;

    fn header_bytes(ver: u8, kind: u8, len: u32) -> [u8; FRAME_HEADER_LEN] {
        let len_bytes = len.to_be_bytes();
        [
            ver,
            kind,
            len_bytes[0],
            len_bytes[1],
            len_bytes[2],
            len_bytes[3],
        ]
    }

    #[test]
    fn frame_type_round_trip_and_invalid_values() {
        let valid = [
            (1_u8, FrameType::Control),
            (2_u8, FrameType::Input),
            (3_u8, FrameType::Video),
            (4_u8, FrameType::File),
            (5_u8, FrameType::Clipboard),
            (6_u8, FrameType::Audio),
            (7_u8, FrameType::Bulk),
        ];

        for (raw, expected) in valid {
            assert_eq!(FrameType::try_from(raw), Ok(expected));
            assert_eq!(u8::from(expected), raw);
        }

        for raw in 0_u8..=u8::MAX {
            if !(1..=7).contains(&raw) {
                assert_eq!(FrameType::try_from(raw), Err(ProtoError::BadType(raw)));
            }
        }
    }

    #[test]
    fn frame_round_trip_all_types() {
        let kinds = [
            FrameType::Control,
            FrameType::Input,
            FrameType::Video,
            FrameType::File,
            FrameType::Clipboard,
            FrameType::Audio,
            FrameType::Bulk,
        ];

        for (idx, kind) in kinds.into_iter().enumerate() {
            let payload = vec![0xA0_u8.wrapping_add(idx as u8), 0x01, 0x02, 0xFF];
            let frame = Frame::new(kind, payload.clone());
            let encoded = frame.encode().expect("valid frame should encode");

            assert_eq!(encoded[0], PROTOCOL_VERSION);
            assert_eq!(encoded[1], u8::from(kind));
            assert_eq!(&encoded[2..6], &(payload.len() as u32).to_be_bytes());
            assert_eq!(&encoded[6..], payload.as_slice());

            let decoded = Frame::decode(&encoded).expect("valid frame should decode");
            assert_eq!(decoded, frame);
        }
    }

    #[test]
    fn frame_zero_length_payload_round_trip() {
        let frame = Frame::new(FrameType::Control, Vec::new());
        let encoded = frame.encode().expect("empty payload frame should encode");
        assert_eq!(encoded, vec![PROTOCOL_VERSION, 1, 0, 0, 0, 0]);

        let decoded = Frame::decode(&encoded).expect("empty payload frame should decode");
        assert_eq!(decoded, frame);
        assert!(decoded.payload.is_empty());
    }

    #[test]
    fn frame_rejects_wrong_version() {
        for bad_ver in [0_u8, 2_u8, 255_u8] {
            let bytes = header_bytes(bad_ver, u8::from(FrameType::Control), 0);
            assert_eq!(
                Frame::decode(&bytes),
                Err(ProtoError::BadVersion {
                    expected: PROTOCOL_VERSION,
                    got: bad_ver,
                })
            );

            let bad_frame = Frame {
                ver: bad_ver,
                kind: FrameType::Control,
                payload: Vec::new(),
            };
            assert_eq!(
                bad_frame.encode(),
                Err(ProtoError::BadVersion {
                    expected: PROTOCOL_VERSION,
                    got: bad_ver,
                })
            );
        }
    }

    #[test]
    fn frame_rejects_unknown_type() {
        for bad_type in [0_u8, 8_u8, 255_u8] {
            let bytes = header_bytes(PROTOCOL_VERSION, bad_type, 0);
            assert_eq!(Frame::decode(&bytes), Err(ProtoError::BadType(bad_type)));
        }
    }

    #[test]
    fn frame_rejects_oversized_length_before_truncation_or_allocation() {
        let over_one = header_bytes(
            PROTOCOL_VERSION,
            u8::from(FrameType::Control),
            (MAX_CONTROL_FRAME + 1) as u32,
        );
        assert_eq!(
            Frame::decode(&over_one),
            Err(ProtoError::TooLarge {
                len: MAX_CONTROL_FRAME + 1,
                max: MAX_CONTROL_FRAME,
            })
        );

        let max_u32 = header_bytes(PROTOCOL_VERSION, u8::from(FrameType::Bulk), u32::MAX);
        assert_eq!(
            Frame::decode(&max_u32),
            Err(ProtoError::TooLarge {
                len: u32::MAX as usize,
                max: MAX_CONTROL_FRAME,
            })
        );

        let custom_limit = 64;
        let frame = Frame::new(FrameType::Control, vec![0_u8; custom_limit + 1]);
        assert_eq!(
            frame.encode_with_limit(custom_limit),
            Err(ProtoError::TooLarge {
                len: custom_limit + 1,
                max: custom_limit,
            })
        );
    }

    #[test]
    fn frame_rejects_truncated_header_and_payload() {
        let valid_empty = header_bytes(PROTOCOL_VERSION, u8::from(FrameType::Input), 0);
        for len in 0..FRAME_HEADER_LEN {
            assert_eq!(
                Frame::decode(&valid_empty[..len]),
                Err(ProtoError::Truncated {
                    expected: FRAME_HEADER_LEN,
                    actual: len,
                })
            );
        }

        let declared_len = 10_usize;
        let mut buf = header_bytes(
            PROTOCOL_VERSION,
            u8::from(FrameType::File),
            declared_len as u32,
        )
        .to_vec();
        buf.extend_from_slice(&[1, 2, 3, 4]); // total = 10, expected = 16

        assert_eq!(
            Frame::decode(&buf),
            Err(ProtoError::Truncated {
                expected: FRAME_HEADER_LEN + declared_len,
                actual: buf.len(),
            })
        );
    }

    #[test]
    fn frame_rejects_trailing_bytes_and_supports_decode_prefix_stream() {
        let f1 = Frame::new(FrameType::Control, b"alpha".to_vec());
        let f2 = Frame::new(FrameType::Clipboard, b"beta-payload".to_vec());
        let mut stream = f1.encode().expect("f1 encodes");
        stream.extend_from_slice(&f2.encode().expect("f2 encodes"));

        assert_eq!(
            Frame::decode(&stream),
            Err(ProtoError::TrailingBytes {
                extra: stream.len() - (FRAME_HEADER_LEN + f1.payload.len()),
            })
        );

        let (decoded1, used1) =
            Frame::decode_prefix(&stream, MAX_CONTROL_FRAME).expect("first frame decodes");
        assert_eq!(decoded1, f1);

        let (decoded2, used2) = Frame::decode_prefix(&stream[used1..], MAX_CONTROL_FRAME)
            .expect("second frame decodes");
        assert_eq!(decoded2, f2);
        assert_eq!(used1 + used2, stream.len());
    }

    #[test]
    fn control_messages_round_trip_directly_and_via_frame_helpers() {
        let hello = Hello {
            version: u32::from(PROTOCOL_VERSION),
            device_id: "0123456789abcdef0123456789abcdef".to_owned(),
            name: "Workstation".to_owned(),
            os: "win".to_owned(),
            cert_fingerprint: vec![0xAA; 32],
            nonce: vec![0x55; 16],
        };
        let state = PermissionState {
            feature: "input".to_owned(),
            direction: "in".to_owned(),
            enabled: false,
        };
        let request = PermissionRequest {
            feature: "screen_view".to_owned(),
            direction: "out".to_owned(),
            reason: "Pair screen preview".to_owned(),
        };
        let revoke = PermissionRevoke {
            feature: "clipboard_in".to_owned(),
            direction: "in".to_owned(),
        };

        assert_eq!(
            Hello::decode(hello.encode_to_vec().as_slice()),
            Ok(hello.clone())
        );
        assert_eq!(
            PermissionState::decode(state.encode_to_vec().as_slice()),
            Ok(state.clone())
        );
        assert_eq!(
            PermissionRequest::decode(request.encode_to_vec().as_slice()),
            Ok(request.clone())
        );
        assert_eq!(
            PermissionRevoke::decode(revoke.encode_to_vec().as_slice()),
            Ok(revoke.clone())
        );

        let hello_frame = encode_control_message(&hello).expect("hello control frame");
        let hello_wire = hello_frame.encode().expect("hello wire encode");
        let hello_decoded_frame = Frame::decode(&hello_wire).expect("hello wire decode");
        assert_eq!(
            decode_control_message::<Hello>(&hello_decoded_frame),
            Ok(hello)
        );

        let state_frame = encode_control_message(&state).expect("state control frame");
        assert_eq!(
            decode_control_message::<PermissionState>(&state_frame),
            Ok(state)
        );

        let req_frame = encode_control_message(&request).expect("request control frame");
        assert_eq!(
            decode_control_message::<PermissionRequest>(&req_frame),
            Ok(request)
        );

        let revoke_frame = encode_control_message(&revoke).expect("revoke control frame");
        assert_eq!(
            decode_control_message::<PermissionRevoke>(&revoke_frame),
            Ok(revoke)
        );
    }

    #[test]
    fn decode_control_message_rejects_non_control_and_invalid_frames() {
        let hello = Hello {
            version: 1,
            device_id: "dev-1".to_owned(),
            name: "Laptop".to_owned(),
            os: "linux".to_owned(),
            cert_fingerprint: vec![1; 32],
            nonce: vec![2; 16],
        };
        let payload = hello.encode_to_vec();

        for kind in [
            FrameType::Input,
            FrameType::Video,
            FrameType::File,
            FrameType::Clipboard,
            FrameType::Audio,
            FrameType::Bulk,
        ] {
            let non_control = Frame::new(kind, payload.clone());
            assert_eq!(
                decode_control_message::<Hello>(&non_control),
                Err(ProtoError::BadType(u8::from(kind)))
            );
        }

        let bad_ver = Frame {
            ver: 9,
            kind: FrameType::Control,
            payload: payload.clone(),
        };
        assert_eq!(
            decode_control_message::<Hello>(&bad_ver),
            Err(ProtoError::BadVersion {
                expected: PROTOCOL_VERSION,
                got: 9,
            })
        );

        let oversized_frame = Frame::new(FrameType::Control, vec![0_u8; MAX_CONTROL_FRAME + 1]);
        assert_eq!(
            decode_control_message::<Hello>(&oversized_frame),
            Err(ProtoError::TooLarge {
                len: MAX_CONTROL_FRAME + 1,
                max: MAX_CONTROL_FRAME,
            })
        );

        let oversized_hello = Hello {
            version: 1,
            device_id: "x".repeat(MAX_CONTROL_FRAME + 1),
            name: String::new(),
            os: String::new(),
            cert_fingerprint: Vec::new(),
            nonce: Vec::new(),
        };
        assert!(matches!(
            encode_control_message(&oversized_hello),
            Err(ProtoError::TooLarge {
                max: MAX_CONTROL_FRAME,
                ..
            })
        ));

        // Truncated varint/wire type in protobuf payload must return DecodeMessage without panicking.
        let malformed_proto = Frame::new(FrameType::Control, vec![0xFF, 0xFF, 0xFF]);
        assert!(matches!(
            decode_control_message::<Hello>(&malformed_proto),
            Err(ProtoError::DecodeMessage(_))
        ));
    }

    #[test]
    fn decoders_never_panic_on_deterministic_pseudo_random_corpus() {
        struct XorShift64(u64);
        impl XorShift64 {
            fn next_u64(&mut self) -> u64 {
                let mut x = self.0;
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                self.0 = x;
                x
            }

            fn fill_bytes(&mut self, len: usize) -> Vec<u8> {
                let mut out = Vec::with_capacity(len);
                while out.len() < len {
                    let chunk = self.next_u64().to_le_bytes();
                    let take = (len - out.len()).min(chunk.len());
                    out.extend_from_slice(&chunk[..take]);
                }
                out
            }
        }

        let mut rng = XorShift64(0x4F6D_6E69_4C69_6E6B);

        // 1) Completely arbitrary byte slices of lengths 0..=256.
        for iter in 0..1024_usize {
            let len = iter % 257;
            let bytes = rng.fill_bytes(len);

            let _ = Frame::decode(&bytes);
            let _ = Frame::decode_prefix(&bytes, MAX_CONTROL_FRAME);
            let _ = Hello::decode(bytes.as_slice());
            let _ = PermissionState::decode(bytes.as_slice());
            let _ = PermissionRequest::decode(bytes.as_slice());
            let _ = PermissionRevoke::decode(bytes.as_slice());

            let control_frame = Frame::new(FrameType::Control, bytes);
            let _ = decode_control_message::<Hello>(&control_frame);
            let _ = decode_control_message::<PermissionState>(&control_frame);
            let _ = decode_control_message::<PermissionRequest>(&control_frame);
            let _ = decode_control_message::<PermissionRevoke>(&control_frame);
        }

        // 2) Valid version + valid frame type header paired with fuzzed declared lengths and payloads.
        for iter in 0..512_usize {
            let kind = ((iter % 7) + 1) as u8;
            let declared_len = match iter % 4 {
                0 => (rng.next_u64() % 128) as u32,
                1 => (MAX_CONTROL_FRAME + (iter % 64)) as u32,
                2 => u32::MAX,
                _ => (iter % 32) as u32,
            };
            let body_len = (rng.next_u64() % 128) as usize;
            let mut framed = header_bytes(PROTOCOL_VERSION, kind, declared_len).to_vec();
            framed.extend_from_slice(&rng.fill_bytes(body_len));

            if let Ok(frame) = Frame::decode(&framed) {
                let _ = decode_control_message::<Hello>(&frame);
                let _ = decode_control_message::<PermissionState>(&frame);
                let _ = decode_control_message::<PermissionRequest>(&frame);
                let _ = decode_control_message::<PermissionRevoke>(&frame);
            }
            let _ = Frame::decode_prefix(&framed, 64);
        }
    }
}
