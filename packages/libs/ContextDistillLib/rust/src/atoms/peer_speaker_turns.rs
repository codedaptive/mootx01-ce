//! Named-peer speaker turns of a source, for the v23 peer lane.

use std::collections::HashSet;
use crate::scanners::scan_fence_open_re;
use crate::shape::{scan_tag_line_with_body, KNOWN_SPEAKERS};
use crate::python_text::py_strip;
use super::speaker_turn::SpeakerTurn;
use super::physical_lines::physical_lines;

/// Metadata labels excluded from the v23 named-peer detector.
const PEER_FIELD_LABELS: &[&str] = &[
    "address", "country", "date", "email", "entity", "id", "location",
    "name", "notes", "phone", "place", "quantity", "status", "subject",
    "title", "type",
];

/// Parse the strict arbitrary-name peer topology introduced by v23.
pub(super) fn peer_speaker_turns(source_chars: &[char]) -> Vec<SpeakerTurn> {
    let lines = physical_lines(source_chars, 0, source_chars.len());
    let mut nonblank_line_count = 0usize;
    let mut markers: Vec<(usize, usize, usize, String)> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    let mut fence_char: Option<char> = None;

    for (line_start, line_end, visible) in &lines {
        // Fence detection mirrors Python FENCE_OPEN_RE.match — anchored at
        // code point 0. scan_fence_open_re returns start_cp = 0 on a match.
        if let Some(fence_match) = scan_fence_open_re(visible).first() {
            if fence_match.start_cp == 0 {
                let marker = fence_match.groups.get(1)
                    .and_then(|group| group.as_ref())
                    .and_then(|token| token.chars().next())
                    .unwrap_or('`');
                if fence_char.is_none() {
                    fence_char = Some(marker);
                } else if fence_char == Some(marker) {
                    fence_char = None;
                }
                continue;
            }
        }
        // Blank-line test uses Python str.strip() semantics via py_strip.
        let visible_chars: Vec<char> = visible.chars().collect();
        if fence_char.is_some() || py_strip(&visible_chars).is_empty() {
            continue;
        }

        nonblank_line_count += 1;
        if let Some((speaker, body_offset)) = scan_tag_line_with_body(visible) {
            labels.push(speaker.clone());
            markers.push((*line_start, *line_end,
                          line_start + body_offset, speaker));
        }
    }

    let distinct: HashSet<&str> = labels.iter().map(String::as_str).collect();
    let switches = labels.windows(2)
        .filter(|pair| pair[0] != pair[1])
        .count();
    let includes_excluded_label = distinct.iter().any(|label| {
        KNOWN_SPEAKERS.contains(label) || PEER_FIELD_LABELS.contains(label)
    });
    if labels.len() < 6 || distinct.len() != 2 || includes_excluded_label
        || labels.len() * 100 / nonblank_line_count.max(1) < 90
        || switches * 100 / labels.len().saturating_sub(1).max(1) < 75
    {
        return Vec::new();
    }

    markers.iter().enumerate().map(|(index, marker)| SpeakerTurn {
        start: marker.0,
        end: markers.get(index + 1)
            .map(|next| next.0)
            .unwrap_or(source_chars.len()),
        first_line_end: marker.1,
        body_start: marker.2,
        speaker: marker.3.clone(),
    }).collect()
}
