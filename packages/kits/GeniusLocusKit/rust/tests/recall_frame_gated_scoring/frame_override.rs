// codechi:test rit
// Test D: an explicit Restricted ceiling surfaces the restricted drawer, so
// the exclusion is frame-driven.

use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin};
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::filter::{Filter, RecallFrame};

use super::support::{default_request, index_drawer, make_corpus, open_one, restricted_frame, NOW};
use crate::attached_corpus::register_attached;

/// Override-frame request that explicitly includes .Restricted sensitivity.
fn restricted_override_request(query: &str) -> GLKRecallRequest {
    let frame = RecallFrame::new(vec![Filter::Unconfirmed, Filter::SensitivityAtMost(AdjectiveSensitivity::Restricted)]);
    GLKRecallRequest::new(
        frame,
        GLKRecallMode::CorpusOnly,
        GLKRecallScoring::Rrf,
        50,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text(query)
}

// ---------------------------------------------------------------------------
// D. Frame override proves sensitivity ceiling is frame-driven, not hardcoded
// ---------------------------------------------------------------------------

#[test]
fn d_sensitivity_frame_override_surfaces_restricted_drawer() {
    let (mut coord, h) = open_one("d");
    let corpus = make_corpus(&coord, &h);

    let restricted = coord
        .capture(&h, restricted_frame("oracle probe canary restricted override"), NOW)
        .expect("capture restricted");
    index_drawer(&corpus, &restricted.id, NOW);
    register_attached(&mut coord, &h, corpus);

    // Default frame excludes restricted.
    let default_result = coord
        .recall_scored(&h, default_request("oracle probe canary", 50), NOW + 1)
        .expect("default recall");
    assert!(
        !default_result.hits.iter().any(|hh| hh.id == restricted.id),
        "restricted drawer must be absent under default frame"
    );

    // Override: explicitly include up to .Restricted sensitivity.
    let override_result = coord
        .recall_scored(&h, restricted_override_request("oracle probe canary"), NOW + 2)
        .expect("override recall");
    assert!(
        override_result.hits.iter().any(|hh| hh.id == restricted.id),
        "restricted drawer MUST surface when frame ceiling includes Restricted (proves frame-driven, not hardcoded); hits: {:?}",
        override_result.hits.iter().map(|hh| &hh.id).collect::<Vec<_>>()
    );
}
