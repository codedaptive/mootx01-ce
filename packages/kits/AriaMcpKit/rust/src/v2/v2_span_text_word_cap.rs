//! The word cap on a v2 recall row's span text.

/// The most words a row's span text carries. `v2_row_span_text` clamps the
/// range end to the span start plus this cap, and GeniusLocusKit's accessor
/// reads that range.
pub const V2_SPAN_TEXT_WORD_CAP: usize = 60;
