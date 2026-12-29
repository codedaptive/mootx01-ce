//! `FederatedRecallResult`: The outcome of a successful grant-gated cross-estate federated read.

use super::*;

/// The outcome of a successful grant-gated cross-estate federated read.
///
/// Returned by
/// `EstateCoordinator::federated_recall` when the source estate holds
/// an active, unexpired grant naming the requester as grantee.
/// Content-level and scope filtering have already been applied; `drawers`
/// contains only rows the authorizing grant permits.
#[derive(Debug)]
pub struct FederatedRecallResult {
    /// Filtered drawers from the source estate.
    pub drawers: Vec<Drawer>,
    /// Primary source-estate rows excluded only by the caller's default
    /// sensitivity ceiling after this grant's content and scope gates.
    pub withheld_by_sensitivity: usize,
    /// The grant that authorized this read.
    pub grant: Grant,
    /// The estate whose content was read (the grantor).
    pub source_handle: EstateHandle,
    /// The estate that requested the read (the grantee named on `grant`).
    pub requester_handle: EstateHandle,
}
