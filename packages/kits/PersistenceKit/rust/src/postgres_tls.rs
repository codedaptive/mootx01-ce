//! PostgreSQL TLS configuration knob.
//!
//! # Summary
//!
//! The `postgres-native-tls = "0.5"` crate has been approved (C-1 per-crate
//! exception recorded in `the Rust PostgreSQL TLS seam`)
//! and is compiled in. `Pool::open_connection` in `postgres/pool_open_connection.rs` uses a
//! `postgres_native_tls::MakeTlsConnector` for `Prefer` and `Require` modes,
//! providing platform TLS (no bundled cryptography).
//!
//! # TLS mode knob
//!
//! | Value      | Behaviour                                                          |
//! |---|---|
//! | `disable`  | `NoTls` — plaintext connection (appropriate for loopback/UNIX socket) |
//! | `prefer`   | Attempt TLS; fall back to plaintext if the server does not support it |
//! | `require`  | TLS mandatory; fail the connection if the server does not offer it |
//! | *(absent)* | Defaults to `prefer` (safe default — encrypts when the server agrees) |
//! | *(unknown)*| Defaults to `prefer` (unknown values are not silently treated as disable) |
//!
//! # No-downgrade guarantee
//!
//! The effective sslmode for a connection is `max(env_mode_rank, dsn_sslmode_rank)`.
//! The env var may raise the security level above what the DSN specifies, but it
//! must never lower what the operator's DSN explicitly requested. See
//! `effective_sslmode` for the full implementation and `SslModeRank` for the
//! ordering. `Pool::open_connection` in `postgres/pool_open_connection.rs` calls `effective_sslmode`
//! and selects the TLS connector from the effective mode, not the raw env mode.

mod effective_sslmode;
mod postgres_tls_mode;
mod ssl_mode_rank;

pub use effective_sslmode::effective_sslmode;
pub use postgres_tls_mode::PostgresTlsMode;
pub use ssl_mode_rank::SslModeRank;
