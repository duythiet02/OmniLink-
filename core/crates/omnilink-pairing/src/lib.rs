//! OmniLink device pairing and trust store crate (M0 stub).
//!
//! Per `docs/01-architecture.md` and `docs/03-security.md`, this crate will implement mutual
//! human-confirmed pairing via PAKE (SPAKE2 + 6-digit SAS) and short-lived one-time QR tokens,
//! rate limiting, encrypted OS-backed trust storage, and peer revocation in Milestone M1.

#![forbid(unsafe_code)]
