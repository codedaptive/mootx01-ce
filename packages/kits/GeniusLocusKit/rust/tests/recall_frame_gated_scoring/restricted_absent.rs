// codechi:test zit
// Tests A and B: restricted drawers are absent from default-frame recall, and
// the withheld count evaluates the queried candidates.

use super::support::{admissible_frame, default_request, index_drawer, make_corpus, open_one, restricted_frame, NOW};
use crate::attached_corpus::register_attached;

// ---------------------------------------------------------------------------
// A. Restricted drawer absent from default recall
// ---------------------------------------------------------------------------

#[test]
// slow: coordinator captures write SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn a_restricted_drawer_absent_from_default_recall() {
    let (mut coord, h) = open_one("a");
    let corpus = make_corpus(&coord, &h);

    let admissible = coord
        .capture(&h, admissible_frame("oracle probe canary admissible content"), NOW)
        .expect("capture admissible");
    index_drawer(&corpus, &admissible.id, NOW);

    let restricted = coord
        .capture(&h, restricted_frame("oracle probe canary restricted content"), NOW + 1)
        .expect("capture restricted");
    index_drawer(&corpus, &restricted.id, NOW + 1);

    register_attached(&mut coord, &h, corpus);

    let result = coord
        .recall_scored(&h, default_request("oracle probe canary", 50), NOW + 2)
        .expect("recall");

    assert!(
        !result.hits.iter().any(|hh| hh.id == restricted.id),
        "restricted drawer MUST be absent from default-frame recall; got hits: {:?}",
        result.hits.iter().map(|hh| &hh.id).collect::<Vec<_>>()
    );
    assert!(
        result.hits.iter().any(|hh| hh.id == admissible.id),
        "admissible drawer MUST surface in recall; hits: {:?}",
        result.hits.iter().map(|hh| &hh.id).collect::<Vec<_>>()
    );
    assert_eq!(
        result.withheld_by_sensitivity, 1,
        "the GLK result must carry the one default-ceiling exclusion"
    );
}

#[test]
// slow: 65 unrelated captures must exceed the shipping frontier_k floor of 64 before the queried restricted candidate is captured.
fn withheld_count_uses_queried_candidates_instead_of_storage_prefix() {
    let (mut coord, h) = open_one("withheld-query");
    for index in 0..65 {
        coord
            .capture(
                &h,
                admissible_frame(&format!("unrelated storage prefix {index}")),
                NOW + index,
            )
            .expect("capture unrelated candidate");
    }
    let restricted = coord
        .capture(
            &h,
            restricted_frame("unique queried restricted needle"),
            NOW + 65,
        )
        .expect("capture queried restricted candidate");
    let corpus = make_corpus(&coord, &h);
    index_drawer(&corpus, &restricted.id, NOW + 65);
    register_attached(&mut coord, &h, corpus);

    let result = coord
        .recall_scored(
            &h,
            default_request("unique queried restricted needle", 1),
            NOW + 100,
        )
        .expect("recall");

    assert_eq!(
        result.withheld_by_sensitivity,
        1,
        "withheld counting must evaluate the query candidate, not an arbitrary storage prefix"
    );
}

// ---------------------------------------------------------------------------
// B. Multiple restricted drawers — none surfaces, all admissible drawers present
// ---------------------------------------------------------------------------

#[test]
// slow: coordinator captures write SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn b_multiple_restricted_drawers_never_surface() {
    let (mut coord, h) = open_one("b");
    let corpus = make_corpus(&coord, &h);

    let admissible_contents = [
        "oracle probe canary alpha",
        "oracle probe canary beta",
        "oracle probe canary gamma",
    ];
    let mut admissible_ids: Vec<String> = Vec::new();
    for (i, c) in admissible_contents.iter().enumerate() {
        let d = coord
            .capture(&h, admissible_frame(c), NOW + i as i64)
            .expect("capture admissible");
        index_drawer(&corpus, &d.id, NOW + i as i64);
        admissible_ids.push(d.id.clone());
    }

    let restricted_contents = [
        "oracle probe canary rho",
        "oracle probe canary sigma",
        "oracle probe canary tau",
    ];
    let mut restricted_ids: Vec<String> = Vec::new();
    for (i, c) in restricted_contents.iter().enumerate() {
        let d = coord
            .capture(&h, restricted_frame(c), NOW + 10 + i as i64)
            .expect("capture restricted");
        index_drawer(&corpus, &d.id, NOW + 10 + i as i64);
        restricted_ids.push(d.id.clone());
    }

    register_attached(&mut coord, &h, corpus);

    let result = coord
        .recall_scored(&h, default_request("oracle probe canary", 50), NOW + 20)
        .expect("recall");

    let leaked: Vec<_> = result.hits.iter().filter(|hh| restricted_ids.contains(&hh.id)).collect();
    assert!(
        leaked.is_empty(),
        "no restricted drawer must appear in recall results; leaked ids: {:?}",
        leaked.iter().map(|hh| &hh.id).collect::<Vec<_>>()
    );

    for id in &admissible_ids {
        assert!(
            result.hits.iter().any(|hh| &hh.id == id),
            "admissible drawer {id} must surface in recall"
        );
    }
}
