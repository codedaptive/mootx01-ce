//! `speaker_turns`: the speaker turns of a source.

use crate::scanners::scan_fence_open_re;
use super::speaker_turn::SpeakerTurn;
use super::known_speaker::known_speaker;
use super::physical_lines::physical_lines;

/// Parse speaker turns from a source document.
///
/// Mirrors Python `_speaker_turns(source)`:
/// - Skips lines inside fenced-code blocks.
/// - Collects `(line_start, line_end, body_start, speaker)` markers.
/// - Builds `SpeakerTurn` instances from consecutive markers.
///
/// Code-point offsets throughout.
pub fn speaker_turns(source_chars: &[char]) -> Vec<SpeakerTurn> {
    let stop = source_chars.len();
    let lines = physical_lines(source_chars, 0, stop);

    let mut markers: Vec<(usize, usize, usize, String)> = Vec::new();
    let mut fence_char: Option<char> = None;

    for (line_start, line_end, visible) in &lines {
        // Fence detection — mirrors `FENCE_OPEN_RE.match(visible)`.
        let fence_matches = scan_fence_open_re(visible);
        if let Some(fm) = fence_matches.first() {
            let token = fm.groups.get(1).and_then(|g| g.as_ref())
                .map(|s| s.as_str()).unwrap_or("");
            let marker_char = token.chars().next().unwrap_or('`');
            if fence_char.is_none() {
                fence_char = Some(marker_char);
            } else if fence_char == Some(marker_char) {
                fence_char = None;
            }
            continue;
        }
        if fence_char.is_some() {
            continue;
        }

        // Try to parse as a known speaker label.
        if let Some((speaker, body_offset)) = known_speaker(visible) {
            // body_offset is relative to `visible`; `line_start` is the
            // global code-point offset.  body_start = line_start + body_offset.
            markers.push((*line_start, *line_end, line_start + body_offset, speaker));
        }
    }

    // Build SpeakerTurn instances.
    let total_len = source_chars.len();
    let mut turns: Vec<SpeakerTurn> = Vec::new();
    for (index, &(start, first_end, body_start, ref speaker)) in markers.iter().enumerate() {
        let end = if index + 1 < markers.len() {
            markers[index + 1].0 // start of next marker's line
        } else {
            total_len
        };
        turns.push(SpeakerTurn {
            start,
            end,
            first_line_end: first_end,
            body_start,
            speaker: speaker.clone(),
        });
    }
    turns
}
