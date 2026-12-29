//! Shared setup for the structured-import tests: the fixed instant, the
//! in-memory estate, the structured fixture and the import helper.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle};
use locus_kit::{
    adjectives::AdjectiveSensitivity,
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::OwnerCredentials,
};
use vault_kit::{Block, DrawerMapping, FactIR, NoteIR};

/// Fixed operation instant so tests are deterministic.
pub(super) const NOW: i64 = 1_765_000_000_000; // ms-since-epoch

/// Open one in-memory estate.
pub(super) fn open_one() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).expect("InMemoryDrawerStore::new"));
    let handle = coord
        .open(store, OwnerCredentials::new("vaultkit-structured-import-tests"), 0, 100)
        .expect("open");
    (coord, handle)
}

/// The shared structured fixture.
/// Carries:
///   - 2 FactIR triples (alice/works_at/acme, acme/located_in/berlin)
///   - 2 scope entries (userId="u-42", agentId="ag-7")
///   - pathComponents = ["projects", "alpha"] (2 levels)
///   - kind = "note"
pub(super) fn structured_note() -> NoteIR {
    let frontmatter = HashMap::new();
    // No explicit room key — forces path_components resolution.

    let facts = vec![
        FactIR::new("alice", "works_at", "acme"),
        FactIR::new("acme", "located_in", "berlin"),
    ];

    let mut scope = BTreeMap::new();
    scope.insert("userId".to_string(), "u-42".to_string());
    scope.insert("agentId".to_string(), "ag-7".to_string());

    let mut note = NoteIR::new(
        "projects/alpha/structured-note",
        vec![Block::markdown("# Structured Note\nThis note carries structure.")],
        frontmatter,
        Vec::new(), // no wikilinks
        vec!["test-tag".to_string()],
        "projects/alpha",
        None,
        None,
    );
    note.facts = facts;
    note.scope = scope;
    note.path_components = vec!["projects".to_string(), "alpha".to_string()];
    // kind stays "note" (default)
    note
}

/// Import the structured note via DrawerMapping and return the outcome.
///
/// `coord` is `&mut` because `import_note` routes through `capture_with_mode`
/// which requires mutable coordinator access.
///
/// Passes empty tombstone and content maps (no prior state) so this helper
/// exercises the first-import path. Tests that need prior-state should call
/// `import_note` directly with populated maps.
pub(super) fn import_structured(
    mapping: &DrawerMapping,
    note: &NoteIR,
    coord: &mut EstateCoordinator,
    handle: &EstateHandle,
) -> vault_kit::ImportOutcome {
    let existing_lineage_ids: HashSet<uuid::Uuid> = HashSet::new();
    let existing_sensitivity: std::collections::HashMap<uuid::Uuid, AdjectiveSensitivity> =
        std::collections::HashMap::new();
    // Empty tombstone set: no previously-erased lineages in this helper.
    let tombstoned_lineage_ids: HashSet<uuid::Uuid> = HashSet::new();
    // Empty content map: no prior content to compare against (first import).
    let existing_content_by_lineage: std::collections::HashMap<uuid::Uuid, String> =
        std::collections::HashMap::new();
    // Empty stableSourceKey map: first import, no prior export paths recorded.
    // Guard cannot fire when existing_lineage_ids is empty.
    let existing_stable_source_key_by_lineage: std::collections::HashMap<uuid::Uuid, String> =
        std::collections::HashMap::new();
    let mut existing_tunnel_sigs: HashSet<Vec<u8>> = HashSet::new();
    mapping
        .import_note(
            note,
            coord,
            handle,
            &existing_lineage_ids,
            &existing_sensitivity,
            &tombstoned_lineage_ids,
            &existing_content_by_lineage,
            &existing_stable_source_key_by_lineage,
            &mut existing_tunnel_sigs,
            NOW,
        )
        .expect("import_note must succeed")
}
