// The request matrix each golden fixture runs.

use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, GLKSubSpanScoring, RecallFallbackPolicy, RecallOrigin,
};
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};

use super::support::GoldenFixture;

fn level_name(level: HydrationLevel) -> &'static str {
    match level { HydrationLevel::Structured => "structured", HydrationLevel::Full => "full", HydrationLevel::BitmapOnly => "bitmapOnly" }
}

/// Every case of one fixture: (case name, request).
pub(super) fn cases(fixture: &GoldenFixture) -> Vec<(String, GLKRecallRequest)> {
    let levels = [HydrationLevel::Structured, HydrationLevel::Full, HydrationLevel::BitmapOnly];
    let request = |mode, scoring, level: HydrationLevel, query: Option<&str>, chain: Vec<Filter>| {
        let mut frame = RecallFrame::new(chain);
        frame.hydration_level = level;
        let r = GLKRecallRequest::new(frame, mode, scoring, fixture.limit, RecallFallbackPolicy::AllowDegraded, RecallOrigin::Internal);
        match query { Some(q) if !q.is_empty() => r.with_query_text(q), _ => r }
    };
    let mut out = Vec::new();
    if fixture.budget_only {
        for level in levels {
            let query = (!fixture.query.is_empty()).then_some(fixture.query.as_str());
            let r = request(GLKRecallMode::UnionBest, GLKRecallScoring::MatrixAware, level, query, vec![Filter::Unconfirmed])
                .with_sub_span_scoring(GLKSubSpanScoring::On);
            out.push((format!("UnionBest MatrixAware {} subSpan", level_name(level)), r));
        }
        return out;
    }
    let plan: [(GLKRecallMode, &[GLKRecallScoring]); 3] = [
        (GLKRecallMode::Hybrid, &[GLKRecallScoring::MatrixAware, GLKRecallScoring::Raw]),
        (GLKRecallMode::CorpusOnly, &[GLKRecallScoring::MatrixAware, GLKRecallScoring::Raw]),
        (GLKRecallMode::UnionBest, &[GLKRecallScoring::MatrixAware, GLKRecallScoring::Raw, GLKRecallScoring::Rrf, GLKRecallScoring::Discriminative]),
    ];
    for (mode, scorings) in plan {
        for &scoring in scorings {
            for level in levels {
                for query in [Some(fixture.query.as_str()), None] {
                    let tag = if query.is_some() { "question" } else { "browse" };
                    out.push((format!("{mode:?} {scoring:?} {} {tag}", level_name(level)),
                              request(mode, scoring, level, query, vec![Filter::Unconfirmed])));
                }
            }
        }
    }
    if let Some(word) = fixture.query.split_whitespace().next() {
        for mode in [GLKRecallMode::Hybrid, GLKRecallMode::UnionBest] {
            for level in levels {
                let chain = vec![Filter::Unconfirmed, Filter::ContentMatches(word.to_string())];
                out.push((format!("{mode:?} MatrixAware {} question contentMatches", level_name(level)),
                          request(mode, GLKRecallScoring::MatrixAware, level, Some(fixture.query.as_str()), chain)));
            }
        }
    }
    out
}
