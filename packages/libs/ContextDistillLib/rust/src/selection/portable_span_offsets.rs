//! `portable_span_offsets`: UTF-8 byte offsets attached to every span.

use std::collections::HashMap;
use serde_json::{json, Value};
use super::span_info::SpanInfo;

/// Attach `start_utf8_byte` and `end_utf8_byte` fields to every span.
///
/// Mirrors Python `_portable_span_offsets(source, spans)`:
/// ```python
/// positions = sorted({pos for span in spans
///                     for pos in (span["start"], span["end"])})
/// utf8_offsets: dict[int, int] = {}
/// previous, byte_offset = 0, 0
/// for position in positions:
///     byte_offset += len(source[previous:position].encode("utf-8"))
///     utf8_offsets[position] = byte_offset
///     previous = position
/// ```
///
/// Code-point positions are the index unit; UTF-8 byte offsets are derived by
/// walking the source exactly once in position order.
pub fn portable_span_offsets(source_chars: &[char], spans: &[SpanInfo]) -> Vec<Value> {
    // Collect and sort all distinct code-point positions.
    let mut positions: Vec<usize> = spans.iter()
        .flat_map(|s| [s.start, s.end])
        .collect();
    positions.sort_unstable();
    positions.dedup();

    // Walk positions in order, accumulating UTF-8 byte offset.
    let mut utf8_offsets: HashMap<usize, usize> = HashMap::new();
    let mut previous: usize = 0;
    let mut byte_offset: usize = 0;
    for &position in &positions {
        // Encode the slice [previous, position) as UTF-8.
        let slice: String = source_chars[previous..position].iter().collect();
        byte_offset += slice.len(); // .len() on String gives UTF-8 byte count
        utf8_offsets.insert(position, byte_offset);
        previous = position;
    }

    // Build output list mirroring Python dict structure.
    spans.iter().map(|span| {
        json!({
            "atom_id": span.atom_id,
            "start": span.start,
            "end": span.end,
            "kind": span.kind,
            "speaker": span.speaker,
            "dependencies": span.dependencies,
            "hard_required": span.hard_required,
            "start_utf8_byte": utf8_offsets.get(&span.start).copied().unwrap_or(0),
            "end_utf8_byte": utf8_offsets.get(&span.end).copied().unwrap_or(0),
        })
    }).collect()
}
