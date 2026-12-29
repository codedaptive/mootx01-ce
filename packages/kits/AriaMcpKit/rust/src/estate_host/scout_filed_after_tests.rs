// codechi:test zut
use genius_locus_kit::brain::signals::ContradictionScoutSignal;
use super::scout_filed_after::scout_filed_after;

#[test]
fn scout_filed_after_rule() {
    let lookback_ms = (ContradictionScoutSignal::HUNT_LOOKBACK_SECONDS * 1_000) as i64;
    let rows = [
        (1_700_000_000_000, None, 1_699_913_600_000),
        (1_700_000_000_000, Some(1_699_990_000_000), 1_699_990_000_000),
    ];
    for (now, previous, expected) in rows {
        assert_eq!(scout_filed_after(now, previous, lookback_ms), expected, "{previous:?}");
    }
}
