// codechi:test zut
use neuron_kit::{rem_alpha_reward_window_since, DreamingPolicy};

#[test]
fn rem_alpha_reward_window_since_vectors() {
    let rows: [(i64, f64, f64); 7] = [
        (300_000, 1_000_000.0, 999_700.0),
        (30_000, 1_000_000.0, 999_970.0),
        (1_500, 10.0, 8.5),
        (1_500, 1_000_000.25, 999_998.75),
        (0, 42.0, 42.0),
        (0, 1_791_220_950.5007, 1_791_220_950.501),
        (1, 1_791_220_950.5007, 1_791_220_950.5),
    ];
    for (tick_interval_ms, now, expected) in rows {
        let policy = DreamingPolicy { tick_interval_ms, ..DreamingPolicy::default() };
        assert_eq!(
            rem_alpha_reward_window_since(&policy, now),
            expected,
            "tick {tick_interval_ms} ms, now {now}"
        );
    }
}

#[test]
fn rem_alpha_reward_window_since_ms_vectors() {
    let rows: [(i64, f64, i64); 12] = [
        (30_000, 1_080_089_557.541, 1_080_089_527_541),
        (30_000, 1_791_220_950.5, 1_791_220_920_500),
        (300_000, 1_791_220_950.5, 1_791_220_650_500),
        (1, 1_791_220_950.5, 1_791_220_950_499),
        (0, 1_791_220_950.5, 1_791_220_950_500),
        (0, 1_791_220_950.5007, 1_791_220_950_501),
        (0, -0.0007, -1),
        (30_000, f64::NAN, -30_000),
        (30_000, f64::INFINITY, 9_223_372_036_854_745_807),
        (30_000, f64::NEG_INFINITY, i64::MIN),
        (0, 1e17, i64::MAX),
        (0, -1e17, i64::MIN),
    ];
    for (tick_interval_ms, now, expected) in rows {
        let policy = DreamingPolicy { tick_interval_ms, ..DreamingPolicy::default() };
        assert_eq!(
            neuron_kit::rem_alpha_reward_window_since_ms(&policy, now),
            expected,
            "row: ({tick_interval_ms}, {now:?}, {expected})"
        );
        assert_eq!(
            rem_alpha_reward_window_since(&policy, now),
            expected as f64 / 1000.0,
            "seconds row: ({tick_interval_ms}, {now:?}, {expected})"
        );
    }
}
