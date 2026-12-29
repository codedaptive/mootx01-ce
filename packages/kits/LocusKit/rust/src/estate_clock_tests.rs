// codechi:test rit
use std::sync::Arc;

use substrate_types::hlc::{HLCGenerator, HLC};
use uuid::Uuid;

use super::{install, node_id, shared};

/// The registry is process-wide and tests run on threads, so every case keys a
/// fresh estate text.
fn fresh() -> String {
    Uuid::new_v4().to_string()
}

#[test]
fn node_id_is_the_masked_fnv1a_32_of_the_text() {
    // FNV-1a 32 of "a" is 0xE40C292C; the top bit is masked off.
    let rows: [(&str, i32); 1] = [("a", 0x640C_292C)];
    for (text, expected) in rows {
        assert_eq!(node_id(text), expected, "node_id({text:?})");
    }
}

#[test]
fn shared_is_one_clock_per_estate_text() {
    let (first, second) = (fresh(), fresh());
    let clock = shared(&first);
    let rows = [("same text", shared(&first), true), ("another text", shared(&second), false)];
    for (case, other, same) in rows {
        assert_eq!(Arc::ptr_eq(&clock, &other), same, "{case}");
    }
}

#[test]
fn install_keeps_the_clock_takes_the_node_and_never_moves_it_backward() {
    // The injected generator is node 7 at (5_000, 2); the next send is at wall
    // time 1_000, so it comes from the clock's state, not the wall clock.
    // (case, whether a clock exists before install, a draw made before install,
    //  the expected next send)
    let rows = [
        ("installed first", false, None, HLC { physical_time: 5_000, logical_count: 3, node_id: 7 }),
        ("installed over an earlier clock", true, None, HLC { physical_time: 5_000, logical_count: 3, node_id: 7 }),
        ("an older state over a drawn clock", true, Some(9_000), HLC { physical_time: 9_000, logical_count: 1, node_id: 7 }),
    ];
    for (case, earlier, drawn_at, expected) in rows {
        let text = fresh();
        let before = earlier.then(|| shared(&text));
        let drawn = drawn_at.map(|now| shared(&text).lock().unwrap().send(now).unwrap());
        let installed = install(&text, HLCGenerator::with_state(7, 5_000, 2));
        if let Some(before) = before {
            assert!(Arc::ptr_eq(&before, &installed), "{case}: same clock");
        }
        assert!(Arc::ptr_eq(&shared(&text), &installed), "{case}: registry holds it");
        let stamp = installed.lock().unwrap().send(1_000).unwrap();
        assert_eq!(stamp, expected, "{case}");
        if let Some(drawn) = drawn {
            assert!(drawn < stamp, "{case}: {stamp:?} sorts after the earlier draw {drawn:?}");
        }
    }
}
