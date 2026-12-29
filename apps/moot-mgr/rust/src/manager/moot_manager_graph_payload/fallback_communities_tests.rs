// codechi:test rit
//! Pins `fallback_communities`' community count for non-finite and out-of-range
//! `community.assignment` values: NaN and -inf give none, +inf and 1e20 stop at the
//! 10,000 cap, and finite values round half away from zero. NaN, ±inf and 1e20 are the
//! cases of the narrowing fix. Swift twin (R-14): `fallbackCommunityCountVectors` in
//! Tests/MootManagerTests/Double+ClampedIntTests.swift.

use std::collections::BTreeMap;

use observer_sink::MetricRow;
use uuid::Uuid;

use super::fallback_communities::fallback_communities;

fn latest_with_assignment(value: f64) -> BTreeMap<(String, String), MetricRow> {
    let row = MetricRow {
        row_id: Uuid::nil(),
        name: "community.assignment".to_string(),
        value,
        tags: BTreeMap::new(),
        ts_epoch: 0.0,
        dropbox_id: String::new(),
    };
    BTreeMap::from([(("e".to_string(), "community.assignment".to_string()), row)])
}

#[test]
fn fallback_community_count_vectors() {
    let rows: [(f64, usize); 9] = [
        (f64::NAN, 0),
        (f64::INFINITY, 10_000),
        (f64::NEG_INFINITY, 0),
        (1e20, 10_000),
        (2.5, 3),
        (2.4, 2),
        (-3.0, 0),
        (9_999.5, 10_000),
        (10_000.4, 10_000),
    ];
    for (value, expected) in rows {
        let count = fallback_communities(&latest_with_assignment(value)).len();
        assert_eq!(count, expected, "community.assignment = {value}");
    }

    // Each community's id is its legend index.
    let ids: Vec<i64> = fallback_communities(&latest_with_assignment(2.5))
        .iter()
        .map(|c| c.id)
        .collect();
    assert_eq!(ids, vec![0, 1, 2], "ids for community.assignment = 2.5");
}
