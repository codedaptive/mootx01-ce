use super::{SourceCatalogEntry, SourceKind};
use crate::estate_types::LatticeAnchor;

impl SourceCatalogEntry {
    /// Construct a source catalog entry from its fields.
    pub fn new(
        id: impl Into<String>,
        kind: SourceKind,
        handle: impl Into<String>,
        lattice_anchor: LatticeAnchor,
        first_seen: i64,
        added_by: impl Into<String>,
    ) -> Self {
        SourceCatalogEntry {
            id: id.into(),
            kind,
            handle: handle.into(),
            lattice_anchor,
            first_seen,
            added_by: added_by.into(),
        }
    }
}
