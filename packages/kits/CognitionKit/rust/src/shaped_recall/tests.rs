// codechi:test rit
use super::*;
use super::support::{coord_with_rows, empty_names, NOW};
use genius_locus_kit::recall::RecallShape;
use locus_kit::filter::Filter;

// SR-1: a known preset runs over the real GLK recall verb and returns matches
// in the PreciseMatch shape; the applied preset echoes the request.
#[test]
fn sr1_known_preset_runs_and_echoes() {
    let (coord, h) = coord_with_rows(&[
        "the cat sat on the mat",
        "a dog ran in the park",
        "cats and dogs are pets",
    ]);
    let out = run(&coord, &h, "cat", "precise", Filter::CurrentlyBelieve, 10, NOW, &empty_names(), None)
        .expect("run");
    assert_eq!(out.applied_preset, "precise");
    assert!(!out.matches.is_empty(), "the shaped recall surfaces rows");
    // .full hydration means the surfaced matches carry their bodies.
    assert!(out.matches.iter().any(|m| !m.content.is_empty()));
}

// SR-4: every roster preset resolves and runs without panic over a real
// estate — proves no preset names a lane the engine cannot honour.
#[test]
fn sr4_every_preset_runs() {
    let (coord, h) = coord_with_rows(&["alpha", "beta", "gamma"]);
    for name in RecallShape::PRESET_NAMES {
        let out = run(&coord, &h, "alpha", name, Filter::CurrentlyBelieve, 5, NOW, &empty_names(), None)
            .unwrap_or_else(|e| panic!("preset {name} failed: {e:?}"));
        let expected = if RecallShape::PRESET_NAMES.contains(&name) {
            name
        } else {
            "balanced"
        };
        assert_eq!(out.applied_preset, expected);
    }
}
