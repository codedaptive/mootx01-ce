//! The estate-lifecycle sidecar file names and the contract schema label.
//!
//! No test file of its own: constants only.

pub const METADATA_FILE: &str = "estate-metadata.json";
pub const OPERATION_STATE_FILE: &str = "operation-state.json";
/// The contract schema version label written for a new estate and assumed
/// when the metadata sidecar is absent.
pub(super) const SCHEMA_VERSION: &str = "1.1";
