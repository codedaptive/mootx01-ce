use genius_locus_kit::branches::BranchId;
use uuid::Uuid;

use crate::error::SubstrateError;

/// Parse a report's estate-free `String` branch id back to a typed
/// `BranchId` for the coordinator's branch registry.
pub(super) fn parse_branch_id(s: &str) -> Result<BranchId, SubstrateError> {
    Uuid::parse_str(s)
        .map_err(|e| SubstrateError::new("promote_branch", format!("bad branch id '{s}': {e}")))
}
