//! The grapheme-widened text of a span's word bounds, checked against its
//! content version.

use corpus_kit::encoder::spanner;
use unicode_segmentation::UnicodeSegmentation;

use super::span_content_version::span_content_version;

/// The text of words `start_word..end_word` in `content`, from the first byte
/// of word `start_word` to the last byte of word `end_word - 1`, widened
/// outward to whole extended grapheme clusters (S-495). Word ranges are
/// CorpusKit's `spanner::word_ranges`, the split the span duty indexes.
///
/// None, so the caller falls back, when `content_version` is empty or is not
/// `span_content_version(content)` (the bounds index other text; empty content
/// from bitmap-only hydration fails here too), or when the bounds are empty or
/// run past the last word.
pub fn span_text<'a>(
    content: &'a str,
    start_word: usize,
    end_word: usize,
    content_version: &str,
) -> Option<&'a str> {
    if content_version.is_empty() || content_version != span_content_version(content) {
        return None;
    }
    let ranges = spanner::word_ranges(content);
    if start_word >= end_word || end_word > ranges.len() {
        return None;
    }
    let (lo, hi) = (ranges[start_word].start, ranges[end_word - 1].end);
    let boundaries = content
        .grapheme_indices(true)
        .map(|(offset, _)| offset)
        .chain(std::iter::once(content.len()));
    let mut lo_boundary = 0;
    let mut hi_boundary = content.len();
    for boundary in boundaries {
        if boundary <= lo {
            lo_boundary = boundary;
        }
        if boundary >= hi {
            hi_boundary = boundary;
            break;
        }
    }
    content.get(lo_boundary..hi_boundary)
}
