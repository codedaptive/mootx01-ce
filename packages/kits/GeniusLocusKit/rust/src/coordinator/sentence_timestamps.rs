//! `EstateCoordinator::sentence_timestamps`: Maps each sentence of the joined cluster text back to
//! the piece (constituent) whose region it starts in, yielding the per-sentence timestamp vector
//! (epoch seconds).

use super::*;

impl EstateCoordinator {
    /// Maps each sentence of the joined cluster text back to the piece
    /// (constituent) whose region it starts in, yielding the per-sentence
    /// timestamp vector (epoch seconds) the distillation pipeline's
    /// TypedDecayWeighting branch consumes. Piece start offsets
    /// (in characters) are
    /// accumulated over the join; sentences are located in order with a
    /// moving cursor. Returns None if any sentence cannot be located —
    /// fail-quiet to the pipeline's uniform document-frequency branch.
    pub(super) fn sentence_timestamps(
        sentences: &[String],
        pieces: &[(String, f64)],
        separator: &str,
        combined: &str,
    ) -> Option<Vec<f64>> {
        if sentences.is_empty() || pieces.is_empty() {
            return None;
        }
        let mut piece_starts: Vec<(usize, f64)> = Vec::with_capacity(pieces.len());
        let mut offset = 0usize;
        for (index, piece) in pieces.iter().enumerate() {
            piece_starts.push((offset, piece.1));
            offset += piece.0.chars().count();
            if index < pieces.len() - 1 {
                offset += separator.chars().count();
            }
        }
        // Byte cursor for the substring search; char offset runs alongside so
        // piece starts (char-counted) compare correctly.
        let mut result: Vec<f64> = Vec::with_capacity(sentences.len());
        let mut cursor_bytes = 0usize;
        for sentence in sentences {
            let found_rel = combined[cursor_bytes..].find(sentence.as_str())?;
            let found_bytes = cursor_bytes + found_rel;
            let start_chars = combined[..found_bytes].chars().count();
            let timestamp = piece_starts
                .iter()
                .rev()
                .find(|(start, _)| *start <= start_chars)
                .map(|(_, ts)| *ts)?;
            result.push(timestamp);
            cursor_bytes = found_bytes + sentence.len();
        }
        Some(result)
    }
}
