// codechi:test zit
use super::*;

#[test]
fn add_sums_live_and_visible_independently() {
    assert_eq!(
        Tally { live: 7, visible: 2 }.add(Tally { live: 4, visible: 3 }),
        Tally { live: 11, visible: 5 }
    );
}

#[test]
fn default_is_additive_identity_on_both_sides() {
    let tally = Tally { live: 9, visible: 4 };
    assert_eq!(tally.add(Tally::default()), Tally { live: 9, visible: 4 });
    assert_eq!(Tally::default().add(tally), Tally { live: 9, visible: 4 });
}
