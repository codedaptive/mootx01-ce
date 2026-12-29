//! LOCUSKIT_SPEC § B-8c: a tunnel whose lifecycle bits 3-5 hold an undeclared
//! raw value (4-7) decodes to `Withdrawn`. It never decodes to `Active`, no read
//! or write path fails because of the raw, and the stored bitmap is not rewritten.
//!
//! The vectors mirror `Tests/LocusKitTests/TunnelLifecycleUndeclaredRawTests.swift`.
//! Each store-level check runs on the in-memory store and on the SQLite store.
//!
//! The tests live under `tunnel_lifecycle_undeclared_raw/`, one file per read or
//! write path; `support.rs` holds the backends, tunnel builders and filing request.

mod support;
mod decode;
mod active_edge_view;
mod atomic_replay;
mod withdrawal_history;
mod respond_guard;
