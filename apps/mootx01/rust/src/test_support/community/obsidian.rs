//! The Obsidian fakes and internals: a vault sync fake, the `Scratch` layout
//! with a coordinator over it, its two estate ids; the sidecar write, the
//! runtime state and phase, the tools' routes, the bookmark's base64 decode,
//! and the coordinator's state lock and service steps through an accessor
//! trait.
//!
//! No test file of its own: it holds only module declarations and re-exports.

mod community_obsidian_coordinator_test_access;
mod fake_vault_sync;
mod obsidian_fake_constants;
mod scratch;
mod sync_event;

pub use crate::community::decode_base64::decode_base64;
pub use crate::community::obsidian::obsidian_dispatch::obsidian_dispatch;
pub use crate::community::obsidian::obsidian_runtime::ObsidianRuntime;
pub use crate::community::obsidian::runtime_phase::RuntimePhase;
pub use crate::community::obsidian::write_obsidian_sidecar::write_obsidian_sidecar;
pub use community_obsidian_coordinator_test_access::CommunityObsidianCoordinatorTestAccess;
pub use fake_vault_sync::FakeVaultSync;
pub use obsidian_fake_constants::{ESTATE, OTHER};
pub use scratch::Scratch;
pub use sync_event::SyncEvent;
