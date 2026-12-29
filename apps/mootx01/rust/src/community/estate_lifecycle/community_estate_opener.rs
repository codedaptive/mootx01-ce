//! `CommunityEstateOpener`: how the lifecycle coordinator reaches the estate.
//!
//! No test file of its own: a trait with no behaviour; the endpoint test files
//! drive the coordinator through a fake opener.

use std::path::PathBuf;

use uuid::Uuid;

use super::estate_open_failure::EstateOpenFailure;

/// Opens the daemon's one estate (Swift `CommunityEstateHost.openEstate`).
pub trait CommunityEstateOpener: Send + Sync {
    /// The estate database file; its existence decides needsCreation.
    fn database_path(&self) -> PathBuf;
    /// Opens the estate, creating the database on a fresh path, and returns
    /// the estate's UUID.
    fn open_estate(&self) -> Result<Uuid, EstateOpenFailure>;
}
