// codechi:test zut
use super::*;

/// A rust-bench manifest dir maps to the lane's tracked results folder.
#[test]
fn maps_source_path_to_lane_results() {
    let p = default_output_dir_in(
        "/w/apps/moot-math-speedtest/rust-bench",
        "2026-10-15",
        "apple-m5-max",
    );
    assert_eq!(
        p,
        PathBuf::from("/w/apps/moot-math-speedtest/results/2026-10-15-apple-m5-max")
    );
}
