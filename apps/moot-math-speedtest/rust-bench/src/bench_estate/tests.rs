// codechi:test zut
use super::*;

/// The bench estate is a label; telemetry stays off, so it routes nowhere.
#[test]
fn bench_estate_is_the_bench_label() {
    assert_eq!(BENCH_ESTATE, "bench");
}
