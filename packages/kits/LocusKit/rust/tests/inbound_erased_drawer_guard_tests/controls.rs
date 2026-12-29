// codechi:test rit
//! Controls: a never-erased drawer and another table still write.

use std::collections::BTreeMap;

use persistence_kit::*;

use super::support::{ID, LEDGER, Backend, estate, file, sent_row, Path, PATHS, send, Minimal, minimal_on};

// Controls

/// A drawer never erased still writes on every path, and a write to another
/// table is untouched by the ledger, even under an erased drawer's id.
#[test]
fn a_never_erased_drawer_and_another_table_still_write() {
    for (n, path) in PATHS.into_iter().enumerate() {
        let e = estate(Backend::InMemory);
        file(&e, ID);
        let mut row = sent_row(e.raw.as_ref(), ID);
        // An insert needs a new id; an upsert rewrites the held drawer.
        let id = match path {
            Path::Insert | Path::InsertInTransaction | Path::InsertThroughCeiling => format!("00000000-0000-4000-8000-00000000000{n}"),
            _ => ID.to_string(),
        };
        row.insert("id".into(), TypedValue::Text(id.clone()));
        row.insert("content".into(), TypedValue::Text("a peer's edit".into()));
        send(&e.raw, path, "drawers", row).unwrap_or_else(|error| panic!("{path:?}: {error:?}"));
        assert_eq!(e.store.get_drawer(&id).unwrap().unwrap().content, "a peer's edit", "{path:?}");
    }
    let m = minimal(true);
    m.raw.row_store().insert(LEDGER, BTreeMap::from([
        ("drawer_id".to_string(), TypedValue::Text(ID.into())),
        ("erased_hlc".to_string(), TypedValue::Text("1".into())),
    ])).unwrap();
    for path in [Path::Upsert, Path::UpsertInTransaction, Path::UpsertThroughCeiling] {
        send(&m.raw, path, "notes", BTreeMap::from([
            ("id".to_string(), TypedValue::Text(ID.into())),
            ("body".to_string(), TypedValue::Text(format!("{path:?}"))),
        ])).unwrap_or_else(|error| panic!("notes {path:?}: {error:?}"));
    }
    assert_eq!(m.raw.row_store().count("notes", None).unwrap(), 1, "another table writes under a ledgered id");
}

fn minimal(with_ledger: bool) -> Minimal { minimal_on(Backend::InMemory, with_ledger) }
