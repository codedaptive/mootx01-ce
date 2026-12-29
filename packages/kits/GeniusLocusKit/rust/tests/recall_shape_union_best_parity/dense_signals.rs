// codechi:test zit
// (a)-(c): RecallShape `dense:<model_id>` weights steer the dense signals in
// the unionBest RRF lane.

use super::support::{mpnet_in_provenance, shape, union_best_rrf, MINILM_ID, MPNET_ID, NOW};
use super::{two_provider_estate, QUERY};

// (a) excluding one dense signal removes exactly that signal's votes from the
//     consensus — the consensus hit names ONLY miniLM after mpnet is excluded.
#[test]
fn excluding_one_dense_signal_removes_its_votes() {
    let (coord, h, ids) = two_provider_estate();
    let consensus_id = &ids[1];

    let full = coord
        .recall_scored(&h, union_best_rrf(QUERY, None), NOW + 2)
        .expect("recall full");
    let excluded = coord
        .recall_scored(
            &h,
            union_best_rrf(QUERY, Some(shape(&[(&format!("dense:{MPNET_ID}"), 0.0)]))),
            NOW + 3,
        )
        .expect("recall excluded");

    // Baseline: both dense signals voted for the consensus drawer.
    let full_expl = full
        .hits
        .iter()
        .find(|hh| &hh.id == consensus_id)
        .map(|hh| hh.explanation.join(" | "))
        .unwrap_or_default();
    assert!(
        full_expl.contains(&format!("vectorDense:{MINILM_ID}")),
        "baseline consensus hit must record the miniLM dense signal; got: {full_expl}"
    );
    assert!(
        full_expl.contains(&format!("vectorDense:{MPNET_ID}")),
        "baseline consensus hit must record the mpnet dense signal; got: {full_expl}"
    );

    // With mpnet excluded, the consensus drawer still surfaces (miniLM ranks it),
    // its provenance names ONLY miniLM, and mpnet is gone entirely.
    let ex_hit = excluded.hits.iter().find(|hh| &hh.id == consensus_id);
    assert!(
        ex_hit.is_some(),
        "consensus drawer must still surface via the forwarding miniLM signal"
    );
    let ex_expl = ex_hit.map(|hh| hh.explanation.join(" | ")).unwrap_or_default();
    assert!(
        ex_expl.contains(&format!("vectorDense:{MINILM_ID}")),
        "with mpnet excluded, the surviving miniLM signal must still be named; got: {ex_expl}"
    );
    assert!(
        !ex_expl.contains(&format!("vectorDense:{MPNET_ID}")),
        "excluding mpnet must remove it from the consensus provenance; got: {ex_expl}"
    );
}

// (b) suppressing a dense signal demotes a drawer it ranks high. The mpnet-ONLY
//     single drawer is the lever: suppression subtracts mpnet's mass so its rank
//     is no better than neutral and never above the consensus drawer. Distinct
//     from exclusion: a suppressed signal still claims provenance.
#[test]
fn suppressing_a_dense_signal_demotes() {
    let (coord, h, ids) = two_provider_estate();
    let single_id = &ids[0];
    let consensus_id = &ids[1];

    let neutral = coord
        .recall_scored(&h, union_best_rrf(QUERY, None), NOW + 2)
        .expect("recall neutral");
    let suppressed = coord
        .recall_scored(
            &h,
            union_best_rrf(QUERY, Some(shape(&[(&format!("dense:{MPNET_ID}"), -1.0)]))),
            NOW + 3,
        )
        .expect("recall suppressed");
    let excluded = coord
        .recall_scored(
            &h,
            union_best_rrf(QUERY, Some(shape(&[(&format!("dense:{MPNET_ID}"), 0.0)]))),
            NOW + 4,
        )
        .expect("recall excluded");

    // Demotion: the mpnet-favoured single drawer must rank no better under
    // suppression than neutral, and never above the consensus drawer.
    let neutral_rank = neutral.hits.iter().position(|hh| &hh.id == single_id);
    let suppressed_rank = suppressed.hits.iter().position(|hh| &hh.id == single_id);
    if let (Some(n), Some(s)) = (neutral_rank, suppressed_rank) {
        assert!(
            s >= n,
            "suppressing mpnet must not improve the mpnet-favoured drawer's rank; neutral={n} suppressed={s}"
        );
    }
    if let (Some(s_idx), Some(c_idx)) = (
        suppressed.hits.iter().position(|hh| &hh.id == single_id),
        suppressed.hits.iter().position(|hh| &hh.id == consensus_id),
    ) {
        assert!(
            c_idx <= s_idx,
            "under suppression the consensus drawer (rank {c_idx}) must rank at/above the suppressed single drawer (rank {s_idx})"
        );
    }

    // Distinct from exclusion: SUPPRESSED mpnet still claims provenance for the
    // single drawer (contributed subtracted mass); EXCLUDED mpnet does not.
    assert!(
        !mpnet_in_provenance(&excluded, single_id),
        "EXCLUDED mpnet must not appear in the single drawer's provenance"
    );
    if suppressed.hits.iter().any(|hh| &hh.id == single_id) {
        assert!(
            mpnet_in_provenance(&suppressed, single_id),
            "SUPPRESSED mpnet still contributed mass, so it stays in the single drawer's provenance"
        );
    }
}

// (c) leave-one-out dense exclusion is deterministic: running the nulled recall
//     twice yields identical ids AND identical fused finals.
#[test]
fn leave_one_out_dense_exclusion_is_deterministic() {
    let (coord, h, _) = two_provider_estate();
    let null_mpnet = || union_best_rrf(QUERY, Some(shape(&[(&format!("dense:{MPNET_ID}"), 0.0)])));

    let a = coord.recall_scored(&h, null_mpnet(), NOW + 2).expect("recall a");
    let b = coord.recall_scored(&h, null_mpnet(), NOW + 3).expect("recall b");

    let a_ids: Vec<&String> = a.hits.iter().map(|hh| &hh.id).collect();
    let b_ids: Vec<&String> = b.hits.iter().map(|hh| &hh.id).collect();
    assert_eq!(a_ids, b_ids, "leave-one-out dense fusion must produce a deterministic id order");
    for (x, y) in a.hits.iter().zip(b.hits.iter()) {
        assert_eq!(x.id, y.id);
        assert_eq!(
            x.score.final_score, y.score.final_score,
            "leave-one-out dense fused finals must be deterministic; {}: a={} b={}",
            x.id, x.score.final_score, y.score.final_score
        );
    }
}
