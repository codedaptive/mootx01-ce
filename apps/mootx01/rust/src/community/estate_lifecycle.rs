//! The six Community estate-lifecycle endpoints (inspect, create, open,
//! migrate, recover, cancel). Rust twin of
//! apps/mootx01/Sources/MootCommunityDaemon/CommunityEstateLifecycleCoordinator*.swift and
//! its model files (EstateMetadata.swift and the others).
//!
//! The coordinator reads and writes two sidecars in its layout directory,
//! `estate-metadata.json` and `operation-state.json`, and reaches the estate
//! only through a `CommunityEstateOpener`. Open failures cross the contract as
//! one of a fixed set of diagnosis sentences, never as raw error text. Each
//! endpoint is one `impl EstateLifecycleCoordinator` file under
//! `estate_lifecycle/`; `state` builds the states they return.
//!
//! No test file of its own: it holds only module declarations and re-exports.

mod cancel;
mod community_estate_opener;
mod create;
mod estate_lifecycle_coordinator;
mod estate_metadata;
mod estate_open_failure;
mod inspect;
pub(crate) mod lifecycle_constants;
mod migrate;
mod open;
mod operation_kind;
mod persisted_operation_state;
pub(crate) mod read_json;
mod recover;
mod refusal_state;
pub(crate) mod state;
pub(crate) mod write_json_atomically;

pub use community_estate_opener::CommunityEstateOpener;
pub use estate_lifecycle_coordinator::EstateLifecycleCoordinator;
pub use estate_metadata::EstateMetadata;
pub use estate_open_failure::EstateOpenFailure;
pub use operation_kind::OperationKind;
pub use persisted_operation_state::PersistedOperationState;
pub(crate) use read_json::read_json;
pub(crate) use write_json_atomically::write_json_atomically;
