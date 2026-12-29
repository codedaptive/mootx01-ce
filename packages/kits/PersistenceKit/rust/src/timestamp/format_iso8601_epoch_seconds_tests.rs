// codechi:test zut
// Rust twin of Tests/PersistenceKitTests/ISO8601EpochSecondsTests.swift.
use super::format_iso8601_epoch_seconds;

#[test]
fn format_iso8601_epoch_seconds_matches_the_swift_fixture() {
    let fixture = include_str!("../../../Tests/Conformance/timestamp_epoch_seconds.tsv");
    let rows: Vec<Vec<&str>> = fixture
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| line.split('\t').collect())
        .collect();
    assert_eq!(rows.len(), 33);
    for row in rows {
        assert_eq!(row.len(), 3, "invalid fixture row: {row:?}");
        let seconds = row[0].parse::<f64>().unwrap_or_else(|error| {
            panic!("{}: invalid seconds {}: {error}", row[2], row[0])
        });
        assert_eq!(format_iso8601_epoch_seconds(seconds), row[1], "{}: {}", row[2], row[0]);
    }
}
