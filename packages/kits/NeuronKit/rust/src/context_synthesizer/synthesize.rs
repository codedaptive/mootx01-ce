// context_synthesizer/synthesize.rs
//
// The `synthesize` function.

use crate::hybrid_recall::RecallPage;

use super::{
    ContextDocument, DrawerRowMeta, make_summary, top_patterns, currently_believed_rate,
    make_recommendations, make_key_insights,
};

/// Synthesize a `ContextDocument` from a recall page and the
/// per-row metadata vector. The metadata vector may be empty, in
/// which case every row is treated with `DrawerRowMeta::default()`.
///
/// `max_key_insights` bounds the excerpted rows. A cue-grounded caller passes its
/// post-rank cap so every ranked survivor is visible in the document; a fixed
/// 3-row excerpt would hide survivors ranked past it.
///
/// Key insights are the first-line excerpt of each row, with no adornment text.
pub fn synthesize(
    page: &RecallPage,
    meta: &[DrawerRowMeta],
    max_key_insights: usize,
) -> ContextDocument {
    let rows = &page.rows;
    if rows.is_empty() {
        return ContextDocument {
            summary: String::new(),
            patterns: Vec::new(),
            success_rate: 0.0,
            average_reward: 0.0,
            recommendations: Vec::new(),
            key_insights: Vec::new(),
        };
    }

    let summary = make_summary(rows, meta);
    let patterns = top_patterns(rows, 5);
    let success_rate = currently_believed_rate(rows, meta);
    let average_reward: f32 = 0.0; // DrawerRow carries no reward field; see spec note.
    let recommendations = make_recommendations(&patterns);
    let key_insights = make_key_insights(rows, meta, max_key_insights.max(1));

    ContextDocument {
        summary,
        patterns,
        success_rate,
        average_reward,
        recommendations,
        key_insights,
    }
}
