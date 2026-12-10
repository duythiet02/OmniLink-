//! OmniLink local network discovery crate (M0 stub).
//!
//! Per `docs/01-architecture.md` and `docs/02-protocol.md`, this crate will implement mDNS
//! discovery (`_omnilink._udp.local`), manual `host[:port]` endpoint entry, TXT record validation,
//! and rate-limited anti-abuse protections in Milestone M1.

#![forbid(unsafe_code)]
