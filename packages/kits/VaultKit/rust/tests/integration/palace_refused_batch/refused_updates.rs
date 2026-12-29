//! A chroma or KG update the state gate refuses is counted, and the import continues.

use std::sync::{Arc, Mutex};

use locus_kit::adjectives::State;
use vault_kit::DrawerMapping;

use super::support::{
    import, lineage_drawers, open_on_held_storage, pend_head, receipts, relabel_chroma_palace,
    rename_kg_entity, write_chroma_palace, write_kg_palace, ALPHA, ENTITY, ROWS,
};
use crate::common::TempPath;

/// A chroma update refused by the state gate is counted, not raised. The rest of the window is
/// committed one frame at a time, and the pended lineage keeps its one pending drawer.
#[test]
fn refused_chroma_update_is_counted_and_import_continues() {
    let palace = TempPath::dir("palace-refused-chroma");
    write_chroma_palace(palace.path(), "public");
    let (coord, handle, storage) = open_on_held_storage();
    let coord = Arc::new(Mutex::new(coord));

    let first = import(&coord, &handle, palace.path()).expect("fixture: import 1 must succeed");
    assert_eq!(first.drawers_written, ROWS, "fixture: import 1 writes every row as a new lineage");

    let pended = DrawerMapping::lineage_id(ALPHA);
    pend_head(&coord.lock().unwrap(), &handle, &storage, pended);
    let content_before = lineage_drawers(&coord.lock().unwrap(), &handle, pended)[0].content.clone();

    relabel_chroma_palace(palace.path(), "private");
    let report = import(&coord, &handle, palace.path())
        .unwrap_or_else(|e| panic!("a refused update must not abort the import: {e:?}"));

    assert_eq!(report.drawers_skipped_partial_write, 1, "the refused update must be counted");
    assert_eq!(report.drawers_updated, ROWS - 1, "every other row is committed as an update");
    assert_eq!(report.drawers_written, 0, "no row is a new lineage on re-import");
    assert_eq!(report.items_skipped, 0, "a refused update is not a plain skip");

    let lineage = lineage_drawers(&coord.lock().unwrap(), &handle, pended);
    assert_eq!(lineage.len(), 1, "the refusal must leave the lineage with its one drawer");
    assert_eq!(
        lineage[0].adjective_bitmap & 63,
        State::Pending.raw_value(),
        "the refused head must still be pending"
    );
    assert_eq!(lineage[0].content, content_before, "the refused head must keep its content");
}

/// A KG entity update refused by the state gate is counted, not raised. The lineage is unchanged,
/// and the import files its receipt.
#[test]
fn refused_kg_entity_update_is_counted_and_import_continues() {
    let palace = TempPath::dir("palace-refused-kg");
    write_kg_palace(palace.path(), "a");
    let (coord, handle, storage) = open_on_held_storage();
    let coord = Arc::new(Mutex::new(coord));

    let first = import(&coord, &handle, palace.path()).expect("fixture: import 1 must succeed");
    assert_eq!(first.drawers_written, 1, "fixture: import 1 writes the entity as a new lineage");

    let lineage_id = DrawerMapping::lineage_id(ENTITY);
    pend_head(&coord.lock().unwrap(), &handle, &storage, lineage_id);

    rename_kg_entity(palace.path(), "b");
    let report = import(&coord, &handle, palace.path())
        .unwrap_or_else(|e| panic!("a refused KG update must not abort the import: {e:?}"));

    assert_eq!(report.drawers_skipped_partial_write, 1, "the refused KG update must be counted");
    assert_eq!(report.drawers_updated, 0, "a refused update is not an update");
    assert_eq!(report.drawers_written, 0, "the entity's lineage already exists");
    assert_eq!(report.items_skipped, 0, "a refused update is not a plain skip");

    let lineage = lineage_drawers(&coord.lock().unwrap(), &handle, lineage_id);
    assert_eq!(lineage.len(), 1, "the refusal must leave the lineage with its one drawer");
    assert_eq!(
        lineage[0].adjective_bitmap & 63,
        State::Pending.raw_value(),
        "the refused head must still be pending"
    );
    assert_eq!(lineage[0].content, "a", "the refused head must keep the name it had");

    let texts = receipts(&coord.lock().unwrap(), &handle);
    assert_eq!(
        texts.len(),
        2,
        "the re-import must file its own receipt; receipts: {texts:?}"
    );
}
