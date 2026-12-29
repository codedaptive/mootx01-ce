// codechi:test rit
use super::*;
use substrate_ml::moment_summary::{MomentSummary, RowLite};
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLC;
use super::support::{capture_at, open_estate};

// CK-MO-1 (Rust): recipe output equals a direct lens call on the SAME GLK
// window reads. Reading both windows through `glk_fingerprints_captured`
// and feeding the lens directly reproduces `run_moment`'s output exactly.
#[test]
fn ck_mo1_matches_direct_lens_call() {
    let (mut coord, handle) = open_estate();

    // Two drawers in the primary window, one in the comparison window.
    capture_at(&mut coord, &handle, "alpha", 1_700_000_100);
    capture_at(&mut coord, &handle, "bravo", 1_700_000_200);
    capture_at(&mut coord, &handle, "charlie", 1_700_001_000);

    let window = (1_700_000_000, 1_700_000_500);
    let comparison_windows = vec![(1_700_000_900, 1_700_001_100)];

    // Build the expected lens input from the same GLK reads run_moment uses.
    let primary_fps = coord
        .glk_fingerprints_captured(&handle, window.0, window.1)
        .unwrap();
    let cmp_fps = coord
        .glk_fingerprints_captured(&handle, comparison_windows[0].0, comparison_windows[0].1)
        .unwrap();
    let primary_rows: Vec<RowLite> = primary_fps
        .iter()
        .map(|&fp| RowLite { fingerprint: fp, capture_hlc: HLC::ZERO })
        .collect();
    let candidate = MomentSummary::or_reduce(&cmp_fps);
    let expected = moment_signature(&primary_rows, &[candidate]);

    let out = run_moment(&coord, &handle, window, &comparison_windows, 1_700_002_000)
        .expect("run_moment must succeed on a live estate");

    assert_eq!(out.window_count, 2, "two drawers captured in the primary window");
    assert_eq!(out.comparison_counts, vec![1], "one drawer in the comparison window");
    assert_eq!(out.result, expected,
        "run_moment must equal the direct lens call on the same window reads");
}

// CK-MO-2 (Rust): empty primary window yields zero signature and empty
// ranking (no drawers captured in range).
#[test]
fn ck_mo2_empty_primary_is_guarded() {
    let (coord, handle) = open_estate();
    let out = run_moment(&coord, &handle, (0, 1), &[], 1_700_000_000)
        .expect("run_moment must succeed on an empty estate");
    assert_eq!(out.window_count, 0);
    assert_eq!(out.result.signature, Fingerprint256::ZERO);
    assert!(out.result.ranking.is_empty());
}

// CK-MO-3 (Rust): non-empty primary window, no comparison windows →
// signature present, empty ranking.
#[test]
fn ck_mo3_no_comparisons_yields_empty_ranking() {
    let (mut coord, handle) = open_estate();
    capture_at(&mut coord, &handle, "solo", 1_700_000_150);
    let out = run_moment(&coord, &handle, (1_700_000_000, 1_700_000_500), &[], 1_700_001_000)
        .expect("run_moment must succeed");
    assert_eq!(out.window_count, 1);
    assert!(out.result.ranking.is_empty());
}
