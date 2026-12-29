//! convergence-kit
//!
//! Sync abstraction layer: core types, wire format, SyncEngine trait, and
//! two backends: None (passthrough) and Federation (Ed25519 peer-to-peer).
//!
//! CloudKit is Apple-only and is not implemented in this crate.

pub mod types;
pub mod outbound_authorization;
pub mod record;
pub mod engine;
pub mod none;
pub mod federation;
pub mod pairing;

pub use types::*;
pub use record::*;
pub use engine::*;
pub use none::*;
pub use federation::*;
pub use pairing::*;
/// Test support (the `test-support` feature only): the Federation observer-drain wait.
#[cfg(feature = "test-support")]
pub use federation::test_support;
