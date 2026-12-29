// brain/span_encode_duty/span_plan.rs — one drawer's span bounds and the texts
// the encoder sees.

use corpus_kit::encoder::{spanner, EncoderModelSpec};

/// The span plan for one drawer: the word bounds of each span and the text
/// the encoder sees for it. `None` when the content has no words or yields
/// no spans.
pub(super) fn span_plan(content: &str, spec: &EncoderModelSpec) -> Option<(Vec<(usize, usize)>, Vec<String>)> {
    let words = spanner::words(content);
    if words.is_empty() {
        return None;
    }
    let bounds = spanner::spans(
        words.len(), spec.window_words, spec.overlap_divisor, spec.max_spans);
    if bounds.is_empty() {
        return None;
    }
    // The encoder applies the model's document prefix itself (contract sheet
    // §7: prefixes belong to the contract layer, never to callers).
    let texts: Vec<String> = bounds
        .iter()
        .map(|(start, end)| words[*start..*end].join(" "))
        .collect();
    Some((bounds, texts))
}
