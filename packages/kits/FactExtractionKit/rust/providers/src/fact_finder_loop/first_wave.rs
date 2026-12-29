//! The loop's first wave of finder windows.
use super::support::byte_offsets;
use super::{FactFinderLoopWindow, FactFinderLoopWord};
use fact_extraction_kit::FactExtractionError;

/// The first wave: from word 0, each window the widest at most
/// `window_tokens` finder tokens (at least one word), the next starting
/// `step_words` later, until a window reaches the last word or a start passes
/// it. A window's end is first found from the words' own counts, then drawn
/// back while its joined text counts over the width.
pub fn first_wave<F>(
    text: &str,
    words: &[FactFinderLoopWord],
    window_tokens: usize,
    step_words: usize,
    mut finder_tokens: F,
) -> Result<Vec<FactFinderLoopWindow>, FactExtractionError>
where
    F: FnMut(&str) -> Result<usize, FactExtractionError>,
{
    let offsets = byte_offsets(text);
    let span = |lo: usize, hi: usize| &text[offsets[words[lo].start]..offsets[words[hi - 1].end]];
    let mut cumulative = vec![0];
    for index in 0..words.len() {
        let next = cumulative[index] + finder_tokens(span(index, index + 1))?;
        cumulative.push(next);
    }
    let n = words.len();
    let mut wave = Vec::new();
    let mut lo = 0;
    // Each start is visited once, so no start's reach is counted twice.
    while lo < n {
        let limit = cumulative[lo] + window_tokens;
        let mut hi = (cumulative.partition_point(|sum| *sum <= limit) - 1).max(lo + 1).min(n);
        while hi > lo + 1 && finder_tokens(span(lo, hi))? > window_tokens {
            hi -= 1;
        }
        wave.push(FactFinderLoopWindow { lo, hi });
        if hi == n {
            break;
        }
        lo += step_words;
    }
    Ok(wave)
}
