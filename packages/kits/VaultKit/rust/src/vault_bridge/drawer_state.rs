//! `DrawerState`: the existing-drawer snapshot every import entry point needs.

use std::collections::HashSet;
use uuid::Uuid;

/// The existing-drawer snapshot every import entry point needs: active lineage
/// ids, the wing set, verbatim content by lineage, and the vault path the export
/// would assign each lineage. Named so a caller that must consult it BEFORE
/// deciding which notes to read can hold it and hand it back to `import_notes`
/// instead of scanning twice.
pub(super) type DrawerState = (
    HashSet<Uuid>,
    HashSet<String>,
    std::collections::HashMap<Uuid, String>,
    std::collections::HashMap<Uuid, String>,
);
