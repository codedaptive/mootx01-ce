// codechi:test zit
// (a) nil-shape back-compat, (b) exclusion, (c) suppression, and the
// distinctness of exclusion and suppression on the hybrid lane.

use std::collections::HashMap;

use genius_locus_kit::recall::{RecallEvidencePath, RecallShape};

use super::{estate_with_drawers, CONTENTS};
use super::support::{hybrid_req, NOW};

// (a) nil-shape back-compat: a nil shape and an explicit all-1.0 shape produce
//     byte-identical fused output.
#[test]
fn nil_shape_equals_all_ones_shape() {
    let (coord, h, _) = estate_with_drawers(&CONTENTS);

    let nil_result = coord
        .recall_scored(&h, hybrid_req("mango fruit recall", None), NOW + 1)
        .expect("recall nil");
    let mut weights = HashMap::new();
    weights.insert("locus".to_string(), 1.0);
    weights.insert("bm25".to_string(), 1.0);
    weights.insert("hamming".to_string(), 1.0);
    let ones = RecallShape::new(weights, None);
    let ones_result = coord
        .recall_scored(&h, hybrid_req("mango fruit recall", Some(ones)), NOW + 1)
        .expect("recall ones");

    let nil_ids: Vec<_> = nil_result.hits.iter().map(|x| x.id.clone()).collect();
    let ones_ids: Vec<_> = ones_result.hits.iter().map(|x| x.id.clone()).collect();
    assert_eq!(nil_ids, ones_ids, "all-1.0 shape must match nil shape order");
    for (a, b) in nil_result.hits.iter().zip(ones_result.hits.iter()) {
        assert_eq!(a.id, b.id);
        assert_eq!(
            a.score.final_score, b.score.final_score,
            "fused final must be byte-identical at weight 1.0 for {}",
            a.id
        );
    }
}

// (b) exclusion: weight 0 drops the excluded lane's votes. With bm25 excluded,
//     every surviving hit must still be reachable via locus or hamming.
#[test]
fn weight_zero_excludes_lane() {
    let (coord, h, _) = estate_with_drawers(&CONTENTS);

    let full = coord
        .recall_scored(&h, hybrid_req("mango fruit recall", None), NOW + 1)
        .expect("recall full");
    let mut w = HashMap::new();
    w.insert("bm25".to_string(), 0.0);
    let excluded = coord
        .recall_scored(
            &h,
            hybrid_req("mango fruit recall", Some(RecallShape::new(w, None))),
            NOW + 1,
        )
        .expect("recall excluded");

    for hit in &excluded.hits {
        let non_bm25 = hit.sources.contains(&RecallEvidencePath::LocusBitmap)
            || hit.sources.contains(&RecallEvidencePath::VectorHamming);
        assert!(
            non_bm25,
            "with bm25 excluded, every surviving hit must have a non-bm25 source; {} sources={:?}",
            hit.id, hit.sources
        );
    }

    let full_by_id: HashMap<_, _> = full
        .hits
        .iter()
        .map(|x| (x.id.clone(), x.score.final_score))
        .collect();
    let saw_change = excluded
        .hits
        .iter()
        .any(|hit| matches!(full_by_id.get(&hit.id), Some(before) if *before != hit.score.final_score));
    assert!(
        saw_change || excluded.hits.len() != full.hits.len(),
        "excluding the bm25 lane must change the fused scores or the surviving set"
    );
}

// (c) suppression: a negative weight DEMOTES a candidate the lane ranks high.
#[test]
fn negative_weight_suppresses_lane() {
    let (coord, h, ids) = estate_with_drawers(&CONTENTS);
    let query = "apple mango banana fruit";

    let neutral = coord
        .recall_scored(&h, hybrid_req(query, None), NOW + 1)
        .expect("recall neutral");
    let mut w = HashMap::new();
    w.insert("bm25".to_string(), -1.0);
    let suppressed = coord
        .recall_scored(&h, hybrid_req(query, Some(RecallShape::new(w, None))), NOW + 1)
        .expect("recall suppressed");

    let target = &ids[0];
    let neutral_rank = neutral.hits.iter().position(|x| &x.id == target);
    let suppressed_rank = suppressed.hits.iter().position(|x| &x.id == target);
    if let (Some(n), Some(s)) = (neutral_rank, suppressed_rank) {
        assert!(
            s >= n,
            "suppressing bm25 must not improve the bm25-favoured drawer's rank; neutral={n} suppressed={s}"
        );
    }
    let neutral_final = neutral.hits.iter().find(|x| &x.id == target).map(|x| x.score.final_score);
    let suppressed_final = suppressed.hits.iter().find(|x| &x.id == target).map(|x| x.score.final_score);
    if let (Some(nf), Some(sf)) = (neutral_final, suppressed_final) {
        assert!(
            sf < nf,
            "negative bm25 weight must lower the bm25-favoured drawer's fused final; neutral={nf} suppressed={sf}"
        );
    }
}

// Distinctness: exclusion (w=0) and suppression (w<0) of the same lane must not
// produce identical output.
#[test]
fn exclusion_and_suppression_differ() {
    let (coord, h, _) = estate_with_drawers(&CONTENTS);
    let query = "apple mango banana fruit";

    let mut w0 = HashMap::new();
    w0.insert("bm25".to_string(), 0.0);
    let excluded = coord
        .recall_scored(&h, hybrid_req(query, Some(RecallShape::new(w0, None))), NOW + 1)
        .expect("recall excluded");
    let mut wn = HashMap::new();
    wn.insert("bm25".to_string(), -1.0);
    let suppressed = coord
        .recall_scored(&h, hybrid_req(query, Some(RecallShape::new(wn, None))), NOW + 1)
        .expect("recall suppressed");

    let ex_ids: Vec<_> = excluded.hits.iter().map(|x| x.id.clone()).collect();
    let sup_ids: Vec<_> = suppressed.hits.iter().map(|x| x.id.clone()).collect();
    let same_order = ex_ids == sup_ids;
    let same_scores = excluded
        .hits
        .iter()
        .zip(suppressed.hits.iter())
        .all(|(a, b)| a.id == b.id && a.score.final_score == b.score.final_score);
    assert!(
        !(same_order && same_scores),
        "exclusion and suppression of the same lane must differ; ex={ex_ids:?} sup={sup_ids:?}"
    );
}
