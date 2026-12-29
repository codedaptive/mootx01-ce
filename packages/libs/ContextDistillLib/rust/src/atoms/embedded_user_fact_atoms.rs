//! Atoms for user facts embedded in answer turns.

use crate::scanners::{scan_embedded_user_fact_re, scan_fence_open_re};
use crate::python_text::is_python_whitespace;
use super::intent_atom::IntentAtom;
use super::known_speaker_sets::KNOWN_ANSWER_SPEAKERS;
use super::append_exact_atom::append_exact_atom;
use super::known_speaker::known_speaker;
use super::physical_lines::physical_lines;

/// Recover embedded user facts from a mixed assistant-reaction+user-fact format.
///
/// Mirrors Python `_embedded_user_fact_atoms(source)`.
///
/// Returns an empty list for most inputs; only activates when the source
/// matches the repeated `timestamp — user: fact` pattern.
pub(super) fn embedded_user_fact_atoms(source_chars: &[char]) -> Vec<IntentAtom> {
    let stop = source_chars.len();
    let lines = physical_lines(source_chars, 0, stop);

    let mut matches: Vec<(usize, usize)> = Vec::new();    // fact spans
    let mut assistant_spans: Vec<(usize, usize)> = Vec::new();
    let mut other_spans: Vec<(usize, usize)> = Vec::new();
    let mut prefix_spans: Vec<(usize, usize)> = Vec::new();
    let mut eligible_lines = 0usize;
    let mut assistant_scaffold_lines = 0usize;
    let mut other_lines = 0usize;
    let mut saw_fence = false;
    let mut fence_char: Option<char> = None;

    for (line_start, _line_end, visible) in &lines {
        let fence_ms = scan_fence_open_re(visible);
        if let Some(fm) = fence_ms.first() {
            saw_fence = true;
            let token = fm.groups.get(1).and_then(|g| g.as_ref())
                .map(|s| s.clone()).unwrap_or_default();
            let mc = token.chars().next().unwrap_or('`');
            if fence_char.is_none() {
                fence_char = Some(mc);
            } else if fence_char == Some(mc) {
                fence_char = None;
            }
            continue;
        }
        if fence_char.is_some() || visible.trim_matches(is_python_whitespace).is_empty() {
            continue;
        }
        eligible_lines += 1;

        // scan_embedded_user_fact_re expects the visible line; it returns the
        // "fact" group. The scan operates on `visible` but we need offsets
        // relative to `line_start` in the full source.
        let fact_ms = scan_embedded_user_fact_re(visible);
        if let Some(m) = fact_ms.first() {
            // groups[1] is the "fact" group.
            if let Some(Some(ref _fact_text)) = m.groups.get(1) {
                // scan_embedded_user_fact_re reports the fact group's span as the
                // match span (start_cp/end_cp), so the fact begins at m.start_cp
                // within `visible`.
                let fact_cp_start = line_start + m.start_cp;
                let fact_cp_end = line_start + m.end_cp;
                // prefix = visible[:start_cp]
                let prefix_visible: String = visible.chars().take(m.start_cp).collect();
                let prefix_trimmed = prefix_visible.trim_end_matches(is_python_whitespace);
                if !prefix_trimmed.is_empty() {
                    // chars().count() — code-point length, not byte length.
                    prefix_spans.push((*line_start, line_start + prefix_trimmed.chars().count()));
                }
                matches.push((fact_cp_start, fact_cp_end));
            }
        } else {
            // Check if this is an assistant-labelled line.
            if let Some((speaker, _)) = known_speaker(visible) {
                if KNOWN_ANSWER_SPEAKERS.contains(&speaker.as_str()) {
                    assistant_scaffold_lines += 1;
                    // chars().count() — code-point length, matches source_chars indexing.
                    assistant_spans.push((*line_start, line_start + visible.chars().count()));
                } else {
                    other_lines += 1;
                    other_spans.push((*line_start, line_start + visible.chars().count()));
                }
            } else {
                other_lines += 1;
                other_spans.push((*line_start, line_start + visible.chars().count()));
            }
        }
    }

    // Trigger condition (mirrors Python):
    // saw_fence or len(matches) < 4 or other_lines > 2
    // or abs(assistant_scaffold_lines - len(matches)) > 1
    // or len(matches) * 2 < eligible_lines - 2
    if saw_fence
        || matches.len() < 4
        || other_lines > 2
        || (assistant_scaffold_lines as isize - matches.len() as isize).abs() > 1
        || matches.len() * 2 < eligible_lines.saturating_sub(2)
    {
        return vec![];
    }

    // Build atoms from inventory (sorted by start, matching Python).
    let mut inventory: Vec<(usize, usize, &str, Option<&str>, bool)> = Vec::new();
    for &(s, e) in &matches {
        inventory.push((s, e, "embedded-timestamped-user-fact", Some("user"), true));
    }
    for &(s, e) in &assistant_spans {
        inventory.push((s, e, "embedded-assistant-turn", Some("assistant"), false));
    }
    for &(s, e) in &other_spans {
        inventory.push((s, e, "embedded-context-line", None, false));
    }
    for &(s, e) in &prefix_spans {
        inventory.push((s, e, "embedded-line-prefix", None, false));
    }
    // Sort by start (mirrors Python `sorted(inventory)`).
    inventory.sort_by_key(|&(s, ..)| s);

    let mut atoms: Vec<IntentAtom> = Vec::new();
    for (s, e, kind, speaker, required) in inventory {
        append_exact_atom(&mut atoms, source_chars, s, e, kind, speaker, vec![], required);
    }
    atoms
}
