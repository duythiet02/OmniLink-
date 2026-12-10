//! OmniLink encrypted LAN transport crate (M0 stub).
//!
//! Per `docs/01-architecture.md` and `docs/02-protocol.md`, this crate will own the QUIC
//! (`quinn`) and TLS 1.3 transport, ALPN `omnilink/1` enforcement, self-signed device
//! certificates, SHA-256 fingerprint pinning, and multiplexed stream/datagram channels in
//! Milestone M1.

#![forbid(unsafe_code)]
