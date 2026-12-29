//! The span text a v2 recall row shows as its bestSpan column.

use genius_locus_kit::span_rerank::SpanRerankHit;
use locus_kit::drawer::Drawer;
use locus_kit::provenance::Sensitivity;

pub use super::v2_span_text_word_cap::V2_SPAN_TEXT_WORD_CAP;

/// The text of the row's best span, read through GeniusLocusKit's
/// `span_text` accessor over at most [`V2_SPAN_TEXT_WORD_CAP`] words from the
/// span's start. `None` when there is no span hit, when the fail-closed
/// decode of the drawer's provenance is neither Normal nor Elevated, or when the accessor refuses the range (a
/// stale content version or an out-of-range span); the row then keeps its
/// first-sentence bestSpan.
pub fn v2_row_span_text(drawer: &Drawer, span_hit: Option<&SpanRerankHit>) -> Option<String> {
    let hit = span_hit?;
    if !matches!(
        Sensitivity::from_provenance_fail_closed(drawer.provenance),
        Sensitivity::Normal | Sensitivity::Elevated
    ) {
        return None;
    }
    let start = hit.best_span_start;
    let end = hit.best_span_end.min(start.saturating_add(V2_SPAN_TEXT_WORD_CAP));
    genius_locus_kit::span_content_version::span_text(&drawer.content, start, end, &hit.content_version)
        .map(str::to_owned)
}
