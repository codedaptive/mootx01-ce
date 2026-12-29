// codechi:test zit
use super::*;

use super::support::{HALF_LIFE, NOW, all, capture_at, coord_with_parent};

// CK-TW-1: equal raw presence. "rising" was filed at NOW and "fading" 9 s
// earlier (9000 ms against a 2000 s half-life). Rising heats; fading cools.
#[test]
fn ck_tw1_recent_room_is_rising() {
    let (coord, h) = coord_with_parent();
    let mut rising_node = String::new();
    for _ in 0..3 {
        let d = capture_at(&coord, &h, "rising", NOW);
        rising_node = d.parent_node_id;
    }
    let mut fading_node = String::new();
    for _ in 0..3 {
        let d = capture_at(&coord, &h, "fading", 1_000);
        fading_node = d.parent_node_id;
    }
    let w = run_theme_weather(&coord, &h, all(), HALF_LIFE, NOW).expect("weather");
    assert_eq!(w[0].category, rising_node, "the recent room is hottest");
    assert!(w[0].momentum > 0.0, "rising is heating");
    assert!(
        w.iter()
            .find(|m| m.category == fading_node)
            .unwrap()
            .momentum
            < 0.0,
        "fading is cooling"
    );
}

// CK-TW-2: an empty estate yields no momentum (guarded).
#[test]
fn ck_tw2_empty_guarded() {
    let (coord, h) = coord_with_parent();
    let w = run_theme_weather(&coord, &h, all(), HALF_LIFE, NOW).expect("weather");
    assert!(w.is_empty());
}
