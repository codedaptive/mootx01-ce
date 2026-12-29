// codechi:test zut
use super::beta_complete_line;

#[test]
fn beta_complete_line_matches_swift() {
    assert_eq!(
        beta_complete_line("REM-BETA"),
        "mootx01 dream: REM-BETA complete — EWC prune, HNSW compact, generation reclaim"
    );
}
