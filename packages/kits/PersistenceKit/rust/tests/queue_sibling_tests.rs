//! Tests for `EstateConfiguration::queue_sibling` — recall-driven dreaming.
//!
//! Coverage:
//!   1. SQLite estate: sibling is at `<estate-dir>/<estate-stem>.<filename>`,
//!      same busy_timeout_secs, encryption_config carried over (mode, key
//!      identifier), residency_hint carried over, sibling estate_id differs
//!      from parent.
//!   2. Cross-estate isolation: two distinct estate DB files in the SAME
//!      directory produce DIFFERENT sibling paths (the core security invariant).
//!   3. InMemory estate: sibling is InMemory, residency_hint carried over,
//!      deterministic sibling ID.
//!   4. PostgreSQL estate: queue_sibling returns StorageError::FeatureGated
//!      (not implemented), never a silent wrong config.
//!   5. Determinism: repeated calls on the same input return equal configs.
//!   6. Different filenames → different sibling IDs.

mod sqlite;
mod other_backends;
