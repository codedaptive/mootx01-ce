// codechi:test rit
//! Deterministic locus ranking (`stable_locus_rank_rows`) and its score ramp.
use super::*;

// ── Locus rank determinism ─────────────────────────────────────────────
// When drawers share one timestamp (common in rapid batch imports), a sort
// without a deterministic tiebreak produces different orders across runs.
// stable_locus_rank_rows sorts by (event_time DESC, content DESC).
// `rank_drawer` builds through Drawer::new, so event_time equals filed_at
// in these fixtures. id (UUID) is minted fresh on each import and must
// NOT be used as a tiebreak — it is non-deterministic across runs.

fn rank_drawer(id: &str, content: &str, filed_at: i64) -> Drawer {
    Drawer::new(id, content, "parent", "actor", filed_at, "m")
}

#[test]
fn stable_locus_rank_rows_is_order_independent_for_equal_filed_at() {
    let t = 1_000_000_i64;
    // content is the deterministic tiebreak: same content every run for the
    // same seed. id (UUID) is minted fresh on each import — not stable.
    let d_low  = rank_drawer("any-a", "aaa content", t);
    let d_high = rank_drawer("any-b", "zzz content", t);

    let r1 = stable_locus_rank_rows(vec![d_low.clone(), d_high.clone()], 2);
    let r2 = stable_locus_rank_rows(vec![d_high.clone(), d_low.clone()], 2);

    let contents1: Vec<&str> = r1.iter().map(|d| d.content.as_str()).collect();
    let contents2: Vec<&str> = r2.iter().map(|d| d.content.as_str()).collect();
    assert_eq!(contents1, contents2,
        "locus rank order must be stable regardless of input order for equal filed_at");

    // Higher content string must rank first (rank-0 = highest score).
    assert_eq!(r1[0].content, d_high.content,
        "higher-content drawer must be rank 0 when filed_at and event_time are tied");
}

#[test]
fn stable_locus_rank_rows_ranks_by_filed_at_desc_first() {
    let d_old = rank_drawer("any-a", "test content", 1_000_000);
    let d_new = rank_drawer("any-b", "test content", 2_000_000);

    // d_new is newer so it must rank first regardless of content.
    let r = stable_locus_rank_rows(vec![d_old.clone(), d_new.clone()], 2);
    assert_eq!(r[0].id, d_new.id,
        "newer filed_at drawer must rank first regardless of content order");
}

/// frontier_k cap must apply AFTER sort, not before.
/// With 3 drawers and frontier_k=2, the returned rows must be the top 2
/// from the sorted ordering — not 2 rows from the delivery order.
#[test]
fn stable_locus_rank_rows_caps_to_frontier_k_after_sort() {
    let t = 1_000_000_i64;
    let d_low  = rank_drawer("any-a", "aaa content", t);
    let d_mid  = rank_drawer("any-b", "bbb content", t);
    let d_high = rank_drawer("any-c", "zzz content", t);
    // Deliberate delivery order: low first, then high, then mid.
    // If cap runs before sort, d_low and d_high survive (first 2 delivered).
    // If cap runs after sort, d_high and d_mid survive (top 2 by content).
    let r = stable_locus_rank_rows(vec![d_low.clone(), d_high.clone(), d_mid.clone()], 2);
    assert_eq!(r.len(), 2, "must return exactly frontier_k rows");
    assert_eq!(r[0].content, d_high.content,
        "highest-content drawer must be rank 0 after sort-then-cap");
    assert_eq!(r[1].content, d_mid.content,
        "middle-content drawer must be rank 1 after sort-then-cap");
}

/// The locus ramp divides by the frontier size, not by the slice length:
/// three rows at frontier_k 64 score 1.0, 63/64, 62/64 (each exact in
/// f32), never 1, 2/3, 1/3.
#[test]
fn locus_rank_score_divides_by_frontier_k_not_slice_length() {
    let slice_len = 3usize;
    let scores: Vec<f32> = (0..slice_len).map(|r| locus_rank_score(r, 64)).collect();
    assert_eq!(scores, vec![1.0, 0.984375, 0.96875]);
    // The slice-length ramp: a different shape, not a constant multiple.
    let by_slice: Vec<f32> = (0..slice_len)
        .map(|r| (slice_len - r) as f32 / slice_len as f32)
        .collect();
    assert_ne!(scores, by_slice);
    // Total on the inputs the guards cover.
    assert_eq!(locus_rank_score(0, 0), 0.0);
    assert_eq!(locus_rank_score(5, 4), 0.0);
}
