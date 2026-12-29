//! `V2ReclassifyFdcLowerError`: how a `moot_reclassify_fdc` lower failed.

use super::V2ScoredRefusal;

/// A reclassify lower failure: the learned scorer's refusal of the call, or
/// any other failure, which stays the opaque `mobility_unavailable` and
/// carries its cause for stderr.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2ReclassifyFdcLowerError {
    Unavailable(String),
    Refused(V2ScoredRefusal),
}
