// codechi:test rit
use super::*;
use substrate_types::hlc::HLC;
use uuid::Uuid;

#[test]
fn erasure_uuid_vector() {
    let stamp = HLC::new(100, 0, 1);
    assert_eq!(erasure_uuid("source-S", stamp), Uuid::parse_str("691659EF-2F6E-59C5-8109-AEECB39D7D2F").unwrap());
}

#[test]
fn stamp_order_vector() {
    let erasure = HLC::new(100, 0, 1);
    for (chunk, covered) in [
        (HLC::new(99, 9, 9), true), (HLC::new(100, 0, 1), true),
        (HLC::new(100, 0, 2), false), (HLC::new(100, 1, 0), false), (HLC::new(101, 0, 0), false),
    ] { assert_eq!(chunk <= erasure, covered, "{chunk:?}"); }
}
