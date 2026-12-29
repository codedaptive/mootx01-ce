// codechi:test zut
use neuron_kit::{rem_alpha_reward_window_since_epoch_ms, DreamingPolicy};

#[test]
fn rem_alpha_reward_window_since_epoch_ms_vectors() {
    let rows: [(i64, i64, i64); 7] = [
        (30_000, 1_080_089_557_541, 1_080_089_527_541),
        (300_000, 1_080_089_557_541, 1_080_089_257_541),
        (0, 1_080_089_557_541, 1_080_089_557_541),
        (30_000, 1_791_220_950_500, 1_791_220_920_500),
        (30_000, 0, -30_000),
        (30_000, i64::MIN + 10, i64::MIN),
        (-5, i64::MAX - 1, i64::MAX),
    ];
    for (tick_interval_ms, now, expected) in rows {
        let policy = DreamingPolicy { tick_interval_ms, ..DreamingPolicy::default() };
        assert_eq!(
            rem_alpha_reward_window_since_epoch_ms(&policy, now),
            expected,
            "row: ({tick_interval_ms}, {now}, {expected})"
        );
    }
}
