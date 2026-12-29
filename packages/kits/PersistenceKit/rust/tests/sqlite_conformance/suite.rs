// codechi:test zit
//! The backend-agnostic conformance suite, and the empty projection, on SQLite.

use crate::common;
use crate::conformance;
use common::ScratchDir;
use conformance::{run_all, vector_fixtures, Factory};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use uuid::Uuid;
use super::support::*;

#[test]
fn sqlite_conformance() {
    // One scratch directory per storage the runner asks for, all removed when
    // the test ends (after the runner has dropped its storages), pass or fail.
    let dirs: std::rc::Rc<std::cell::RefCell<Vec<ScratchDir>>> = Default::default();
    let made = dirs.clone();
    let factory: Factory = Box::new(move || {
        let scratch = ScratchDir::new("pk_conf");
        let path = scratch.path().join("estate.sqlite");
        made.borrow_mut().push(scratch);
        let config = EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: path.to_string_lossy().into_owned(),
                busy_timeout_secs: 5.0,
            },
        );
        Box::new(SqliteStorage::new(config).expect("open sqlite storage")) as Box<dyn Storage>
    });
    run_all("SQLite", &factory);
    vector_fixtures("SQLite", &factory);
}

/// An empty dataset projection returns every column, as `None` does.
#[test]
fn empty_projection_returns_every_column_sqlite() {
    use persistence_kit::dataset_store::DatasetSchema;
    use persistence_kit::{ColumnDeclaration, TypedValue};
    use std::collections::BTreeMap;

    let storage = make_sqlite_nesting_storage();
    let ds = storage.dataset_store().expect("dataset_store");
    let id = Uuid::new_v4();
    let schema = DatasetSchema {
        columns: vec![ColumnDeclaration::text("col_a"), ColumnDeclaration::int("col_b")],
        primary_key_column: None,
    };
    ds.create_dataset(id, &schema, &[]).expect("create_dataset");
    let expected = BTreeMap::from([
        ("col_a".to_string(), TypedValue::Text("hello".to_string())),
        ("col_b".to_string(), TypedValue::Int(42)),
    ]);
    ds.append_rows(id, &[expected.clone()]).expect("append_rows");

    let projections: [Option<&[String]>; 2] = [None, Some(&[])];
    for columns in projections {
        let rows = ds.query_rows(id, None, &[], None, None, columns).expect("query_rows");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].values, expected, "None and an empty projection return every dataset column");
    }
    ds.drop_dataset(id).expect("drop_dataset");
}
