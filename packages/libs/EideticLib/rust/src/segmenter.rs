//! Deterministic delimiter-based sentence segmentation.
//!
//! Splits on `.`, `!`, `?`, and `\n`, keeping each terminator at the end of
//! its segment. This module implements the delimiter algorithm only.
//!
//! Algorithm invariant: segments concatenate back to the original input with
//! no gaps, overlaps, or reordering (total coverage). Downstream CorpusKit
//! chunking relies on this invariant.

/// Segment `text` into sentences using the deterministic delimiter
/// algorithm. Splits on `.`, `!`, `?`, and `\n`, preserving the
/// terminator at the end of each segment.
///
/// Behaviour:
/// - Empty input → empty `Vec`.
/// - Non-empty input where no delimiter is found → the whole input
///   as one segment.
/// - Otherwise each delimited run is a segment; any trailing text
///   after the last delimiter is its own segment.
/// - Segments concatenate back to the original input (total
///   coverage).
///
/// UTF-8 correctness: `char_indices` yields `(byte_offset, char)`
/// pairs; segment slices are taken at those byte offsets, so no
/// codepoint is ever split across a segment boundary.
pub fn sentences(text: &str) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }

    let mut out: Vec<String> = Vec::new();
    let mut last_start: usize = 0; // byte offset of the current segment start

    for (byte_idx, ch) in text.char_indices() {
        if ch == '.' || ch == '!' || ch == '?' || ch == '\n' {
            // Include the terminator in this segment. `ch.len_utf8()`
            // is 1 for all four sentinel chars (ASCII), but written
            // generically so the arithmetic is self-documenting.
            let end = byte_idx + ch.len_utf8();
            out.push(text[last_start..end].to_string());
            last_start = end;
        }
    }

    // Trailing remainder: text after the last terminator. With no terminator
    // at all, `last_start` is still 0, so non-empty input always leaves this
    // function with at least one segment.
    if last_start < text.len() {
        out.push(text[last_start..].to_string());
    }

    out
}

#[cfg(test)]
mod segmenter_tests;
