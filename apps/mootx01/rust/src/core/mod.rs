//! core/mod.rs — installer-core for the Rust vertical.

pub(crate) mod backup_beside;
pub(crate) mod build_frame;
/// Hinnant's civil-calendar (year, month, day) from days since the Unix epoch.
pub(crate) mod civil_from_days;
pub mod clients;
/// A new file only its owner can open, private from creation (Unix 0600,
/// Windows PersistenceKit's owner-only create).
pub mod create_owner_only;
pub mod daemon_client;
pub mod depth;
pub mod derive_hash_error;
/// `derive_hash` at an explicit iteration count (the sensitivity hashes' KDF).
mod derive_hash_with_iterations;
pub mod desktop_ext;
/// The Windows base-directory adoption capsule's command-layer entry point,
/// `adopt_before_catalog_open`; `estate_open::catalog()` runs it before every
/// catalog open.
pub mod estate_adoption;
/// Single-call funnel for catalog opens: runs Windows base-directory adoption
/// (a no-op on non-Windows and adopted machines) then opens the catalog.
/// Commands call `crate::core::estate_open::catalog(selecting)`.
pub mod estate_open;
/// A resident's exit on a dead request gate: fatal line, last-exit report, marker removal, exit 75.
pub mod gate_liveness_exit;
/// Plugin-owned MCP connections: ownership of an existing direct entry and
/// install-time dedupe.
pub mod mcp_ownership;
pub mod merge;
pub mod paths;
pub mod permissions;
/// The tier a permission migration moves an existing entry to.
pub mod permissions_migration_target;
pub mod platform_log;
pub mod prompt_answer;
pub mod release;
pub mod resident_marker;
/// What the estate's `estate.pid` says about a resident serving it.
pub mod resident_finding;
pub(crate) mod runs_inside;
pub(crate) mod same_windows_path;
pub(crate) mod home_dir;
pub(crate) mod local_app_data;
pub mod sensitivity_crypto;
/// Sidecar storage for the install's per-tier PBKDF2-HMAC-SHA256 owner
/// password hashes (out-of-band sensitivity grants and the `db delete` owner
/// gate, Rust/Linux/Windows path). An absent tier is sealed.
pub mod sensitivity_hashes;
pub mod service;
/// Owner identity verification (`verify_owner`) for `mootx01 unlock/lock`
/// and `mootx01 db delete` (Rust/Linux/Windows path). Reads the
/// sensitivity_hashes sidecar, prompts for the tier-specific password on the
/// controlling terminal with echo disabled (never stdin), verifies via PBKDF2;
/// unlock then POSTs to the daemon's
/// /api/control/unlock endpoint.
pub mod unlock_authority;
/// TTL-cached upstream-release advisory for the resident daemon's ping/status tools.
pub mod update_advisor;
pub(crate) mod unix_now_secs;
