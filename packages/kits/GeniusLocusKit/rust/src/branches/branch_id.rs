// branch_id.rs — BranchId, the identifier minted for a COW branch.

use uuid::Uuid;

/// Unique identifier for a COW branch, minted at derivation.
pub type BranchId = Uuid;
