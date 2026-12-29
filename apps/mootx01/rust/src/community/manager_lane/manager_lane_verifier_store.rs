//! `ManagerLaneVerifierStore`: where the gate keeps the manager lane verifier.
//!
//! No test file of its own: a trait with no behaviour; its two conformers
//! have their own tests.

use super::manager_lane_file_error::ManagerLaneFileError;
use super::manager_lane_verifier::ManagerLaneVerifier;

/// The gate calls both methods with its lock released.
pub trait ManagerLaneVerifierStore: Send + Sync {
    /// The stored verifier, or `None` when none has been saved.
    fn load(&self) -> Result<Option<ManagerLaneVerifier>, ManagerLaneFileError>;
    /// Replaces any stored verifier.
    fn save(&self, verifier: ManagerLaneVerifier) -> Result<(), ManagerLaneFileError>;
}
