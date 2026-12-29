//! Import ignores an old export's `distilled_from_sources` frontmatter key.

use std::sync::{Arc, Mutex};

use vault_kit::drawer_mapping::resolve_drawer_node_names;

use crate::charter_support::{bridge, current_drawers, open_simple, temp_vault, NOW};

// ─────────────────────────────────────────────────────────────────
// `_distilled_from` provenance as tunnel, not body text
// ─────────────────────────────────────────────────────────────────

/// Import of a hand-written note carrying a `distilled_from_sources:` frontmatter
/// key: the note becomes one drawer with its body as content, and the key
/// creates no tunnel.
#[test]
fn import_ignores_distilled_from_sources_key() {
    let vault = temp_vault("dfs-key");
    let inbox = vault.path().join("inbox");
    std::fs::create_dir_all(&inbox).expect("create inbox dir");
    std::fs::write(
        inbox.join("handwritten.md"),
        "---\nwing: notes\nroom: inbox\ndistilled_from_sources: notes/raw-memories;notes/archive\n---\nA hand-written note with no links.\n",
    )
    .expect("write handwritten note");

    let (coord, handle) = open_simple("dfs-key");
    let coord = Arc::new(Mutex::new(coord));
    let report = bridge(&coord)
        .import_vault(vault.path(), &handle, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("import_vault");
    assert_eq!(report.drawers_written, 1, "the one hand-written note is imported");
    assert_eq!(report.tunnels_created, 0, "the distilled_from_sources key creates no tunnel");

    let imported = current_drawers(&coord.lock().unwrap(), &handle);
    let names = resolve_drawer_node_names(&coord.lock().unwrap(), &handle, &imported);
    let drawer = imported
        .iter()
        .find(|d| names.get(&d.parent_node_id).map(|(_, r)| r.as_str()) == Some("inbox"))
        .expect("drawer in room inbox");
    assert_eq!(drawer.content, "A hand-written note with no links.\n");

    let (wing, _) = names.get(&drawer.parent_node_id).cloned().unwrap_or_default();
    let tunnels = coord
        .lock()
        .unwrap()
        .estate_for(&handle)
        .expect("estate_for")
        .tunnels_from_wing(&wing)
        .expect("tunnels_from_wing");
    assert!(tunnels.is_empty(), "no stored tunnel of any label leaves the wing; got {:?}", tunnels);
}
