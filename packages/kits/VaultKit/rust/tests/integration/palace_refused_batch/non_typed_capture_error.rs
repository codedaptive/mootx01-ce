//! A capture error that is not a typed discipline refusal still aborts the import.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use persistence_kit::{Column, StoragePredicate, TypedValue};

use super::support::{import, open_on_held_storage, relabel_chroma_palace, write_chroma_palace};
use crate::common::TempPath;

/// A capture error that is not a typed discipline refusal still aborts the import. The root node
/// is retired in storage, so `capture_batch` finds no estate root and fails with a non-typed
/// error that must come back as `Err`.
#[test]
fn non_typed_capture_error_still_throws() {
    let palace = TempPath::dir("palace-root-missing");
    write_chroma_palace(palace.path(), "public");
    let (coord, handle, storage) = open_on_held_storage();
    let coord = Arc::new(Mutex::new(coord));
    import(&coord, &handle, palace.path()).expect("fixture: import 1 must succeed");

    storage
        .row_store()
        .update(
            "nodes",
            BTreeMap::from([("lifecycle".to_string(), TypedValue::Int(1))]),
            &StoragePredicate::And(vec![
                StoragePredicate::IsNull(Column::new("nodes", "parent_id")),
                StoragePredicate::Eq(Column::new("nodes", "depth"), TypedValue::Int(0)),
            ]),
        )
        .expect("retire the estate root row");

    relabel_chroma_palace(palace.path(), "private");
    let err = import(&coord, &handle, palace.path())
        .expect_err("a non-typed capture error must still abort the import");
    let text = format!("{err:?}");
    assert!(
        text.contains("capture_batch: estate root node"),
        "the error must name the missing estate root node: {text}"
    );
}
