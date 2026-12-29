//! mootx01_cli — library root for the Rust `mootx01` binary.
//!
//! Everything lives in the library (the binary is a thin shell) so tests can
//! exercise the full parse→dispatch path without spawning a process — the
//! same discipline as moot-mgr's manager_cli.rs.
//!
//! Module map:
//!   cli       — argv → typed Command, help text, exit-code policy (§2, §4, §5)
//!   community — Community contract identity, estate-lifecycle, review, transfer and LAN tools
//!   commands  — one module per subcommand (§4.1–§4.8)
//!   core      — installer-core: paths, client registry, config merge,
//!               backups, permissions, database manager, service backends
//!               (checked against shared conformance vectors)
//!   review    — deterministic review session engine.
//!               Pure SHA-256-based ID derivation; its canonical JSON is
//!               byte-identical to the shared testdata/review-vectors/*.json
//!               parity vectors.
//!   obsidian  — Obsidian sync-status state machine.
//!               Parses ObsidianStatus from JSON, enforces contract invariants
//!               (checkpointAt/recordCount pairing, pendingCount<=totalCount),
//!               and produces byte-identical canonical JSON against the shared
//!               testdata/obsidian-vectors/*.json parity vectors.

pub mod cli;
pub mod commands;
pub mod community;
pub mod core;
mod grapheme_prefix;
/// Deterministic review session engine.
///
/// Exported publicly so integration tests and future CLI commands can
/// compose with the engine without duplicating the derivation logic.
pub mod review;
/// Obsidian sync-status state machine.
///
/// Implements the ObsidianStatus discriminated union, canonical JSON
/// serialization, and transition helpers (disable, retry-guard). Output is
/// byte-identical to every entry in apps/mootx01/testdata/obsidian-vectors/*.json.
pub mod obsidian;

/// Test-only seam: the shared fakes and fixtures, the scratch-directory guard,
/// and re-exports of the internals the integration group (tests/integration/*)
/// reaches. Built for this crate's unit tests and with the `test-support`
/// feature, which only scripts/moot-test's test runs turn on.
#[cfg(any(test, feature = "test-support"))]
pub mod test_support;

mod current_version;
pub use current_version::CURRENT_VERSION;
mod release_date;
pub use release_date::RELEASE_DATE;

/// Exit codes per spec §5.
pub mod exit;
