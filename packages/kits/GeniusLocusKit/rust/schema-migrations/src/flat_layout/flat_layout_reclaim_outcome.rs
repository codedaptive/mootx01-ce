use std::path::PathBuf;

use super::{FlatLayoutOutcome, ReclaimRefusal};

/// What one `FlatLayoutMigration::reclaim_default_slot` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlatLayoutReclaimOutcome {
    /// No catalog estate was retired; this is the plain move's outcome.
    Moved(FlatLayoutOutcome),
    /// The seeded-only catalog estate's `retired` files were removed and the
    /// flat estate's `moved` files took their place.
    Reclaimed { retired: Vec<String>, moved: Vec<String> },
    /// The catalog estate is not proven to hold only seeded charters. Neither
    /// estate was moved or removed.
    Refused { flat: PathBuf, catalog: PathBuf, reason: ReclaimRefusal },
}
