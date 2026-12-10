//! OmniLink session state machine and central permission engine crate (M0 stub).
//!
//! Per `docs/01-architecture.md` and `docs/03-security.md`, this crate will implement the peer
//! session lifecycle (`IDLE` through `READY` and `REVOKED`) and the central per-peer,
//! per-direction permission engine enforcing fail-closed receiver-side consent in Milestone M1.

#![forbid(unsafe_code)]
