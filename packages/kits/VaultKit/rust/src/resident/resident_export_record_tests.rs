// codechi:test rit
use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use crate::resident::resident_export_record::ResidentExportRecord;
use crate::resident::resident_exported_note::ResidentExportedNote;

fn exported(path: &str) -> ResidentExportedNote {
    ResidentExportedNote {
        lineage_id: Uuid::from_u128(7),
        vault_path: path.to_owned(),
        text: "rendered".to_owned(),
        estate_content: "body".to_owned(),
    }
}

#[test]
fn a_new_record_holds_no_notes_and_no_write() {
    assert_eq!(ResidentExportRecord::default().snapshot(), (vec![], false));
    assert_eq!(ResidentExportRecord::default().skipped(), HashSet::new());
}

#[test]
fn rendered_notes_are_kept_until_the_write_returns() {
    let record = ResidentExportRecord::default();
    record.rendered(vec![exported("a.md"), exported("b.md")]);
    assert_eq!(record.snapshot(), (vec![exported("a.md"), exported("b.md")], false));
    record.mark_written();
    assert_eq!(record.snapshot(), (vec![exported("a.md"), exported("b.md")], true));
}

#[test]
fn projected_row_ids_answer_by_lineage_and_a_later_projection_replaces_them() {
    let record = ResidentExportRecord::at(42);
    assert_eq!(record.stamped_at(), 42);
    assert_eq!(record.drawer_id(Uuid::from_u128(7)), None);
    record.projected(HashMap::from([(Uuid::from_u128(7), "row-7".to_owned())]));
    assert_eq!(record.drawer_id(Uuid::from_u128(7)).as_deref(), Some("row-7"));
    assert_eq!(record.drawer_id(Uuid::from_u128(8)), None);
    record.projected(HashMap::from([(Uuid::from_u128(8), "row-8".to_owned())]));
    assert_eq!(record.drawer_id(Uuid::from_u128(7)), None);
    assert_eq!(record.drawer_id(Uuid::from_u128(8)).as_deref(), Some("row-8"));
}

#[test]
fn a_later_render_replaces_the_earlier_notes() {
    let record = ResidentExportRecord::default();
    record.rendered(vec![exported("a.md")]);
    record.rendered(vec![exported("b.md")]);
    assert_eq!(record.snapshot(), (vec![exported("b.md")], false));
}

#[test]
fn skipped_paths_add_up_across_calls() {
    let record = ResidentExportRecord::default();
    record.skip(HashSet::from(["a.md".to_owned()]));
    record.skip(HashSet::from(["b.md".to_owned(), "a.md".to_owned()]));
    assert_eq!(record.skipped(), HashSet::from(["a.md".to_owned(), "b.md".to_owned()]));
}
