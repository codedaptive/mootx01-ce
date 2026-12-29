use std::path::PathBuf;
use rusqlite::{config::DbConfig, Connection};
use uuid::Uuid;

pub const VARIANTS: [&str; 9] = [
    "HIST_SWIFT",
    "HIST_RUST",
    "SENTINEL",
    "SENTINEL_ZERO",
    "STALE_ROW",
    "STALE_CHRONO",
    "OLD_SHAPE",
    "SENTINEL_RUST",
    "STALE_ROW_RUST",
];

pub fn conformance_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join("Tests").join("Conformance")
}

pub fn fixture_file_name(variant: &str) -> String {
    format!("historical_{}.flat.sqlite", variant.to_ascii_lowercase())
}

pub fn fixture_path(variant: &str) -> PathBuf {
    conformance_dir().join(fixture_file_name(variant))
}

pub fn variant_number(variant: &str) -> u32 {
    let index = VARIANTS.iter().position(|v| *v == variant).expect("a known historical variant");
    index as u32 + 1
}

pub fn row_id(variant: u32, role: u32) -> Uuid {
    Uuid::parse_str(&format!("{variant:08x}-0000-4000-8000-{role:012x}")).expect("a fixture row id")
}

pub fn event_id(variant: u32, role: u32) -> Uuid {
    Uuid::parse_str(&format!("{variant:08x}-0000-4000-9000-00000000e{role:03}")).expect("a fixture event id")
}

pub fn assert_dqs(conn: &Connection, expected: bool, when: &str) {
    let dml = conn.db_config(DbConfig::SQLITE_DBCONFIG_DQS_DML).expect("read DQS DML");
    let ddl = conn.db_config(DbConfig::SQLITE_DBCONFIG_DQS_DDL).expect("read DQS DDL");
    assert_eq!((dml, ddl), (expected, expected), "DQS at {when}");
}
