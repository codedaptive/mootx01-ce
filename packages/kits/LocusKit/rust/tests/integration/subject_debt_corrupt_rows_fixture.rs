use std::collections::BTreeMap;

use locus_kit::drawer::Drawer;
use rusqlite::{types::Value, Connection};
use uuid::Uuid;

pub(crate) const NOW: i64 = 1_700_000_000;

pub(crate) fn make_id() -> String {
    Uuid::new_v4().to_string()
}

pub(crate) fn sample_drawer(id: &str) -> Drawer {
    let mut drawer = Drawer::new(
        id,
        "The quarterly planning meeting moved to Thursday. Sarah sends invites Monday.",
        "00000000-0000-4000-8000-000000000001",
        "bilby",
        NOW,
        "test-v1",
    );
    drawer.udc_code = "001".to_string();
    drawer
}

pub(crate) fn blob_id_row(raw: &Connection) -> BTreeMap<String, Value> {
    let mut statement = raw.prepare("SELECT * FROM drawers WHERE typeof(id) = 'blob'").unwrap();
    let names: Vec<String> = statement.column_names().into_iter().map(str::to_string).collect();
    statement
        .query_row([], |row| names.iter().enumerate().map(|(i, name)| Ok((name.clone(), row.get::<_, Value>(i)?))).collect())
        .unwrap()
}
