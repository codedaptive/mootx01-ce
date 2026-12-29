// codechi:test zit
//! `CompactEdge` time-suffix and `topology_epoch_seconds` unit tests.

use super::{topology_epoch_seconds, CompactEdge};

#[test]
fn canonical_iso_parses_to_epoch_seconds() {
    assert_eq!(topology_epoch_seconds(Some("1970-01-01T00:00:00Z")), Some(0));
    assert_eq!(topology_epoch_seconds(Some("2026-06-09T20:13:05Z")), Some(1_781_035_985));
    assert_eq!(topology_epoch_seconds(Some("2026-06-09T20:13:05.999Z")), Some(1_781_035_985));
    assert_eq!(topology_epoch_seconds(Some("2026-06-09T20:13:05+00:00")), None);
}

#[test]
fn compact_edge_temporal_suffix_is_variable_length() {
    let derived = serde_json::to_string(&CompactEdge {
        si: 0, ti: 1, w: 0.3, et: 1, born: None, dead: None,
    }).unwrap();
    let live = serde_json::to_string(&CompactEdge {
        si: 0, ti: 1, w: 1.0, et: 0, born: Some(100), dead: None,
    }).unwrap();
    let dead = serde_json::to_string(&CompactEdge {
        si: 0, ti: 1, w: 1.0, et: 0, born: Some(100), dead: Some(200),
    }).unwrap();
    assert_eq!(derived, "[0,1,0.3,1]");
    assert_eq!(live, "[0,1,1.0,0,100]");
    assert_eq!(dead, "[0,1,1.0,0,100,200]");
}
