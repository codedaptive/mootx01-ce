use rusqlite::{Connection, OpenFlags};

pub(super) struct Observer(pub(super) Connection);

impl Observer {
    pub(super) fn open(path: &str) -> Self {
        Self(
            persistence_kit::sqlite_open_v2(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
                .expect("SQLite initialization must succeed")
                .expect("observer open"),
        )
    }

    fn pragma(&self, name: &str) -> i64 {
        self.0.query_row(&format!("PRAGMA {name}"), [], |r| r.get(0)).expect("pragma")
    }

    pub(super) fn data_version(&self) -> i64 {
        self.pragma("data_version")
    }

    pub(super) fn schema_version(&self) -> i64 {
        self.pragma("schema_version")
    }

    pub(super) fn audit_columns(&self) -> Vec<String> {
        let mut stmt = self.0.prepare(r#"PRAGMA table_info("_storagekit_audit")"#).expect("table_info");
        stmt.query_map([], |r| r.get::<_, String>(1))
            .expect("query table_info")
            .map(|name| name.expect("column name"))
            .collect()
    }

    pub(super) fn audit_table_present(&self) -> bool {
        let count: i64 = self
            .0
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = '_storagekit_audit'",
                [],
                |r| r.get(0),
            )
            .expect("count the audit table");
        count > 0
    }

    pub(super) fn audit_rows(&self) -> i64 {
        self.0.query_row(r#"SELECT COUNT(*) FROM "_storagekit_audit""#, [], |r| r.get(0)).expect("count audit rows")
    }
}
