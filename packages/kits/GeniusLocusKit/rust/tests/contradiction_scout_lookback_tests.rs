// codechi:test zut

use genius_locus_kit::brain::signals::ContradictionScoutSignal;

#[test]
fn contradiction_scout_lookback_is_one_cadence() {
    assert_eq!(ContradictionScoutSignal::HUNT_LOOKBACK_SECONDS, 86_400);
}
