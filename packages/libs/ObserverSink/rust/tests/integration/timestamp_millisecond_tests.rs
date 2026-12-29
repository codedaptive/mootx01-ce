use observer_sink::StatsStore;
use std::collections::BTreeMap;

struct TempDb {
    path: String,
}

impl TempDb {
    fn new() -> Self {
        let path = std::env::temp_dir()
            .join(format!("observer-sink-timestamp-{}.sqlite", uuid::Uuid::new_v4()))
            .to_string_lossy()
            .to_string();
        Self { path }
    }

    fn open_store(&self) -> StatsStore {
        let store = StatsStore::new(&self.path).expect("create store");
        store.open().expect("open store");
        store
    }

    fn raw_text(&self, sql: &str) -> String {
        let conn = persistence_kit::encryption::sqlite_open_v2(
            &self.path,
            rusqlite::OpenFlags::default(),
        )
        .expect("SQLite initialisation")
        .expect("open raw database");
        conn.query_row(sql, [], |row| row.get(0)).expect("read raw text")
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
        let _ = std::fs::remove_file(format!("{}-wal", self.path));
        let _ = std::fs::remove_file(format!("{}-shm", self.path));
    }
}

fn insert_metric(store: &StatsStore, seconds: f64) {
    store.insert_metric("timestamp", 1.0, &BTreeMap::new(), seconds, "box")
        .expect("insert metric");
}

fn stored_metric_timestamp(seconds: f64) -> String {
    let db = TempDb::new();
    let store = db.open_store();
    insert_metric(&store, seconds);
    store.close().expect("close store");
    db.raw_text("SELECT ts FROM metric_samples")
}

fn stored_cutoff_timestamp(seconds: f64) -> String {
    let db = TempDb::new();
    let store = db.open_store();
    store.delete_metrics_before(seconds, 0.0).expect("delete metrics");
    store.close().expect("close store");
    db.raw_text("SELECT value FROM control WHERE key = 'retention_cutoff'")
}

#[test]
fn metric_fractional_milliseconds() {
    assert_eq!(stored_metric_timestamp(1_700_000_000.123), "2023-11-14T22:13:20.123Z");
}

#[test]
fn metric_millisecond_carry() {
    assert_eq!(stored_metric_timestamp(1_700_000_000.9996), "2023-11-14T22:13:21.000Z");
}

#[test]
fn metric_negative_fraction_rounds_to_epoch() {
    assert_eq!(stored_metric_timestamp(-0.0004), "1970-01-01T00:00:00.000Z");
}

#[test]
fn metric_ceiling_carry_clamps() {
    assert_eq!(stored_metric_timestamp(253_402_300_799.9996), "9999-12-31T23:59:59.999Z");
}

#[test]
fn metric_half_millisecond_rounds_up() {
    assert_eq!(stored_metric_timestamp(0.0625), "1970-01-01T00:00:00.063Z");
}

#[test]
fn event_fractional_milliseconds() {
    let db = TempDb::new();
    let store = db.open_store();
    store.insert_event("capture", 1, "row", "estate", 1_700_000_000.123, "box")
        .expect("insert event");
    store.close().expect("close store");
    assert_eq!(db.raw_text("SELECT ts FROM event_samples"), "2023-11-14T22:13:20.123Z");
}

#[test]
fn retention_cutoff_fractional_milliseconds() {
    assert_eq!(stored_cutoff_timestamp(1_700_000_000.123), "2023-11-14T22:13:20.123Z");
}

#[test]
fn retention_cutoff_fractional_boundary() {
    let db = TempDb::new();
    let store = db.open_store();
    for seconds in [1_700_000_000.122, 1_700_000_000.123, 1_700_000_000.124] {
        insert_metric(&store, seconds);
    }
    assert_eq!(store.delete_metrics_before(1_700_000_000.123, 1_700_000_000.123).expect("delete metrics"), 1);
    store.close().expect("close store");

    let conn = persistence_kit::encryption::sqlite_open_v2(
        &db.path,
        rusqlite::OpenFlags::default(),
    )
    .expect("SQLite initialisation")
    .expect("open raw database");
    let mut statement = conn.prepare("SELECT ts FROM metric_samples ORDER BY ts").expect("prepare query");
    let timestamps: Vec<String> = statement.query_map([], |row| row.get(0))
        .expect("query timestamps")
        .collect::<Result<_, _>>()
        .expect("read timestamps");
    assert_eq!(timestamps, ["2023-11-14T22:13:20.123Z", "2023-11-14T22:13:20.124Z"]);
}

#[test]
fn topology_generated_at_fractional_milliseconds() {
    let db = TempDb::new();
    let store = db.open_store();
    store.write_topology_snapshot("e", 1_700_000_000.123, "{}", None)
        .expect("write topology snapshot");
    store.close().expect("close store");
    assert_eq!(db.raw_text("SELECT generated_at FROM topology_snapshots"), "2023-11-14T22:13:20.123Z");
}

#[test]
fn aggregate_fractional_milliseconds() {
    let db = TempDb::new();
    let store = db.open_store();
    insert_metric(&store, 1_700_000_000.123);
    let aggregates = store.query_metric_aggregates_by_dropbox(&["box"]).expect("query aggregates");
    store.close().expect("close store");
    assert_eq!(aggregates.first().and_then(|aggregate| aggregate.last_metric_ts.as_deref()), Some("2023-11-14T22:13:20.123Z"));
}

#[test]
fn aggregate_pre_gregorian_matches_stored_timestamp() {
    let db = TempDb::new();
    let store = db.open_store();
    insert_metric(&store, -15_000_000_000.123);
    let aggregates = store.query_metric_aggregates_by_dropbox(&["box"]).expect("query aggregates");
    store.close().expect("close store");
    let stored = db.raw_text("SELECT ts FROM metric_samples");
    assert_eq!(stored, "1494-09-01T21:19:59.877Z");
    assert_eq!(aggregates.first().and_then(|aggregate| aggregate.last_metric_ts.as_deref()), Some(stored.as_str()));
}

#[test]
fn retention_cutoff_pre_gregorian_matches_codec() {
    assert_eq!(stored_cutoff_timestamp(-15_000_000_000.123), "1494-09-01T21:19:59.877Z");
}
