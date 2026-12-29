// SourcesPlacement: the wings and rooms an import's sources sit in.

use std::collections::{BTreeMap, BTreeSet};

/// The wings and rooms an import's sources sit in (`sources_placement`).
#[derive(Default)]
pub(crate) struct SourcesPlacement {
    /// Admitted source ids found among the import's ids.
    pub sources: std::collections::HashSet<String>,
    /// Lowercase ids of the wings holding at least one of them.
    pub wings: BTreeSet<String>,
    /// Room id -> (room name, owning wing id) for the rooms holding one.
    pub rooms: BTreeMap<String, (String, String)>,
}
