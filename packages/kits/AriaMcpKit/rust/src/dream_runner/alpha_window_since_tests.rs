// codechi:test zut
use super::alpha_window_since::alpha_window_since;

#[test]
fn alpha_window_since_is_now_less_one_tick() {
    let now = 1_791_220_950.5;
    let rows = [
        ("tick 30 s", 30_000, "2026-10-05T17:22:00.500Z"),
        ("tick 300 s", 300_000, "2026-10-05T17:17:30.500Z"),
        ("tick 1 ms", 1, "2026-10-05T17:22:30.499Z"),
        ("tick 0", 0, "2026-10-05T17:22:30.500Z"),
    ];
    for (name, tick, expected) in rows {
        assert_eq!(alpha_window_since(now, tick), expected, "row {name}");
    }
}
