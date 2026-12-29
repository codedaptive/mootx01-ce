//! The Community Obsidian endpoints: their result models, the two
//! sidecars, the vault note count, the coordinator over a vault sync, and the
//! tools' routes and listings. Rust twin of
//! apps/mootx01/Sources/MootCommunityDaemon/: its Obsidian*.swift model files and
//! CommunityObsidianCoordinator.swift, and of the Obsidian routing and listing
//! in CommunityContractDispatch.swift.
//!
//! `obsidian_dispatch` routes the six tools for `CommunityDispatch` and
//! answers them without a coordinator; `obsidian_tool_specs` lists them.
//!
//! The outcome unions return the MCP envelope of the endpoints' result shapes;
//! the status answer is `crate::obsidian::ObsidianStatus` in its canonical
//! JSON. `CommunityObsidianCoordinator` serves the six endpoints over a
//! `VaultSync`, one `impl` file per group of endpoints. It keeps the vault
//! authorization in `obsidian-authorization.json` and the sync state in
//! `obsidian-state.json` in the layout directory, in Swift's Codable form, so
//! either port reads the other's sidecars. The sidecar types and the reason
//! codes are `pub(super)` items, visible only inside `obsidian/`; the runtime
//! state and phase, the sidecar write and `obsidian_dispatch` are
//! crate-visible so `crate::test_support` can re-export them for the
//! integration group.
//!
//! No test file of its own: it holds only module declarations and re-exports.

mod community_obsidian_coordinator;
mod count_vault_notes;
mod obsidian_authorization;
mod obsidian_constants;
mod obsidian_disable_outcome;
pub(crate) mod obsidian_dispatch;
mod obsidian_enable_outcome;
mod obsidian_reads;
mod obsidian_recovery;
mod obsidian_retry_outcome;
pub(crate) mod obsidian_runtime;
mod obsidian_service;
mod obsidian_switches;
mod obsidian_tool_specs;
mod persisted_authorization;
mod persisted_sync_state;
pub(crate) mod runtime_phase;
mod status_envelope;
mod vault_selection_outcome;
mod vault_sync;
pub(crate) mod write_obsidian_sidecar;

pub use community_obsidian_coordinator::CommunityObsidianCoordinator;
pub use count_vault_notes::count_vault_notes;
pub use obsidian_authorization::ObsidianAuthorization;
pub use obsidian_disable_outcome::ObsidianDisableOutcome;
pub use obsidian_enable_outcome::ObsidianEnableOutcome;
pub use obsidian_retry_outcome::ObsidianRetryOutcome;
pub use obsidian_tool_specs::obsidian_tool_specs;
pub use vault_selection_outcome::VaultSelectionOutcome;
pub use vault_sync::VaultSync;
pub(crate) use obsidian_dispatch::obsidian_dispatch;
