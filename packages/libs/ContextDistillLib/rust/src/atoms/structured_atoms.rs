//! `structured_atoms`: the structural atoms of a source.
//! Over 150 lines: one public function and its private helper `is_fence_close`, kept whole: splitting the function would change its logic.

use std::collections::HashSet;
use crate::scanners::{
    scan_diagram_re, scan_fence_open_re, scan_field_line_re, scan_date_re,
    scan_table_separator_re,
};
use crate::shape::scan_date_lead;
use crate::python_text::is_python_whitespace;
use super::intent_atom::IntentAtom;
use super::append_exact_atom::append_exact_atom;
use super::heading_level::heading_level;
use super::indent_width::indent_width;
use super::is_list_line::is_list_line;
use super::physical_lines::physical_lines;
use super::pipe_spans::pipe_spans;
use super::sentence_spans::sentence_spans;

/// Detect a fence-closing line for a given marker character.
///
/// Mirrors `re.match(rf"^\s*{re.escape(marker)}{{3,}}\s*$", line)`.
/// `marker_char` is either `` ` `` or `~`.
fn is_fence_close(line: &str, marker_char: char) -> bool {
    let chars: Vec<char> = line.chars().collect();
    let n = chars.len();
    let mut i = 0;
    // Skip ^\s*
    while i < n && is_python_whitespace(chars[i]) { i += 1; }
    // Need at least 3 marker chars.
    let fence_start = i;
    while i < n && chars[i] == marker_char { i += 1; }
    if i - fence_start < 3 { return false; }
    // Skip trailing \s*
    while i < n && is_python_whitespace(chars[i]) { i += 1; }
    // Must reach end.
    i == n
}

/// Build non-overlapping, exact, indivisible document atoms for
/// the sub-range `source_chars[start..stop]`.
///
/// Mirrors Python `_structured_atoms(source, start=0, end=None)`.
///
/// Returns `(atoms, unsupported_kinds)` where `unsupported_kinds` is a
/// sorted deduplicated list of unsupported structural shapes encountered.
pub fn structured_atoms(
    source_chars: &[char],
    start: usize,
    stop: usize,
) -> (Vec<IntentAtom>, Vec<String>) {
    let lines = physical_lines(source_chars, start, stop);
    let mut atoms: Vec<IntentAtom> = Vec::new();
    let mut unsupported: Vec<String> = Vec::new();
    let mut index = 0usize;

    while index < lines.len() {
        let (line_start, line_end, ref visible) = lines[index];

        // Skip blank lines.
        if visible.trim_matches(is_python_whitespace).is_empty() {
            index += 1;
            continue;
        }

        // --- timeline-entry / field-entry check ---
        let adjacent_field = {
            let prev_ok = index > 0
                && !scan_field_line_re(&lines[index - 1].2).is_empty();
            let next_ok = index + 1 < lines.len()
                && !scan_field_line_re(&lines[index + 1].2).is_empty();
            prev_ok || next_ok
        };
        let date_entry = scan_date_lead(visible)
            && scan_date_re(visible).len() <= 1;
        if date_entry || (scan_field_line_re(visible).len() > 0 && adjacent_field) {
            let kind = if date_entry { "timeline-entry" } else { "field-entry" };
            append_exact_atom(&mut atoms, source_chars, line_start, line_end, kind, None, vec![], false);
            index += 1;
            continue;
        }

        // --- fenced-code block ---
        let fence_matches = scan_fence_open_re(visible);
        if let Some(fm) = fence_matches.first() {
            let token = fm.groups.get(1).and_then(|g| g.as_ref())
                .map(|s| s.clone()).unwrap_or_default();
            let marker_char = token.chars().next().unwrap_or('`');
            let mut finish = index + 1;
            let mut closed = false;
            while finish < lines.len() {
                if is_fence_close(&lines[finish].2, marker_char) {
                    finish += 1;
                    closed = true;
                    break;
                }
                finish += 1;
            }
            let atom_end = if finish > 0 { lines[finish - 1].1 } else { line_end };
            let kind = if closed { "fenced-code" } else { "unsupported-unclosed-fence" };
            if !closed {
                unsupported.push("unclosed-fence".to_string());
            }
            append_exact_atom(&mut atoms, source_chars, line_start, atom_end, kind, None, vec![], false);
            index = finish;
            continue;
        }

        // --- indented-code block ---
        if visible.starts_with("    ") || visible.starts_with('\t') {
            let mut finish = index + 1;
            while finish < lines.len() {
                let candidate = &lines[finish].2;
                if candidate.trim_matches(is_python_whitespace).is_empty()
                    || candidate.starts_with("    ")
                    || candidate.starts_with('\t')
                {
                    finish += 1;
                } else {
                    break;
                }
            }
            append_exact_atom(
                &mut atoms, source_chars,
                line_start, lines[finish - 1].1,
                "indented-code", None, vec![], false,
            );
            index = finish;
            continue;
        }

        // --- heading ---
        if heading_level(visible).is_some() {
            // Each heading is its own atom (not grouping its section).
            append_exact_atom(&mut atoms, source_chars, line_start, line_end, "heading", None, vec![], false);
            index += 1;
            continue;
        }

        // --- table: current line has '|' AND next line is a separator ---
        if index + 1 < lines.len()
            && visible.contains('|')
            && !scan_table_separator_re(&lines[index + 1].2).is_empty()
        {
            let mut finish = index + 2;
            while finish < lines.len() && lines[finish].2.contains('|') {
                finish += 1;
            }
            append_exact_atom(
                &mut atoms, source_chars,
                line_start, lines[finish - 1].1,
                "table", None, vec![], false,
            );
            index = finish;
            continue;
        }

        // --- diagram ---
        if !scan_diagram_re(visible).is_empty() {
            let mut finish = index + 1;
            while finish < lines.len() {
                let candidate = &lines[finish].2;
                if !scan_diagram_re(candidate).is_empty() || candidate.trim_matches(is_python_whitespace).is_empty() {
                    finish += 1;
                } else {
                    break;
                }
            }
            append_exact_atom(
                &mut atoms, source_chars,
                line_start, lines[finish - 1].1,
                "diagram", None, vec![], false,
            );
            index = finish;
            continue;
        }

        // --- list-item ---
        if is_list_line(visible) {
            let parent_indent = indent_width(visible);
            let mut finish = index + 1;
            while finish < lines.len() {
                let candidate = &lines[finish].2;
                if is_list_line(candidate) {
                    if indent_width(candidate) <= parent_indent {
                        break;
                    }
                    finish += 1;
                    continue;
                }
                if candidate.trim_matches(is_python_whitespace).is_empty()
                    || candidate.starts_with("  ")
                    || candidate.starts_with('\t')
                {
                    finish += 1;
                } else {
                    break;
                }
            }
            append_exact_atom(
                &mut atoms, source_chars,
                line_start, lines[finish - 1].1,
                "list-item", None, vec![], false,
            );
            index = finish;
            continue;
        }

        // --- paragraph (possibly subdivided into sentences or pipe entries) ---
        let mut finish = index + 1;
        while finish < lines.len() {
            let candidate = &lines[finish].2;
            if candidate.trim_matches(is_python_whitespace).is_empty() {
                break;
            }
            if !scan_fence_open_re(candidate).is_empty()
                || candidate.starts_with("    ")
                || candidate.starts_with('\t')
                || heading_level(candidate).is_some()
                || is_list_line(candidate)
                || !scan_diagram_re(candidate).is_empty()
            {
                break;
            }
            if finish + 1 < lines.len()
                && candidate.contains('|')
                && !scan_table_separator_re(&lines[finish + 1].2).is_empty()
            {
                break;
            }
            finish += 1;
        }

        let atom_end = lines[finish - 1].1;
        let paragraph: String = source_chars[line_start..atom_end].iter().collect();
        let sents = sentence_spans(&paragraph, line_start);
        let pipes = pipe_spans(&paragraph, line_start);

        let subdivisions: Vec<(usize, usize, String)> = if sents.len() > 1 {
            sents
        } else if pipes.len() > 1 {
            pipes
        } else {
            vec![]
        };

        if !subdivisions.is_empty() {
            for (sub_start, sub_end, _) in subdivisions {
                append_exact_atom(
                    &mut atoms, source_chars,
                    sub_start, sub_end,
                    "sentence-or-entry", None, vec![], false,
                );
            }
            index = finish;
            continue;
        }

        // Plain paragraph (or oversized).
        let para_bytes = paragraph.len(); // UTF-8 bytes.
        // Python: len(paragraph.encode("utf-8")) > 4096
        let kind = if para_bytes > 4096 {
            unsupported.push("oversized-unstructured-paragraph".to_string());
            "unsupported-oversized-unstructured"
        } else {
            "paragraph"
        };
        append_exact_atom(&mut atoms, source_chars, line_start, atom_end, kind, None, vec![], false);
        index = finish;
    }

    // --- Link headings: each non-heading atom depends on its nearest heading ---
    // Mirrors Python heading_stack logic.
    let mut linked: Vec<IntentAtom> = Vec::new();
    let mut heading_stack: Vec<(usize, usize)> = Vec::new(); // (level, atom_id)

    for atom in &atoms {
        let mut dependencies = atom.dependencies.clone();
        if atom.kind == "heading" {
            let level = heading_level(&atom.text).unwrap_or(7);
            while heading_stack.last().map_or(false, |&(l, _)| l >= level) {
                heading_stack.pop();
            }
            if let Some(&(_, parent_id)) = heading_stack.last() {
                if !dependencies.contains(&parent_id) {
                    dependencies.push(parent_id);
                }
            }
            heading_stack.push((level, atom.atom_id));
        } else if let Some(&(_, head_id)) = heading_stack.last() {
            if !dependencies.contains(&head_id) {
                dependencies.push(head_id);
            }
        }
        // dict.fromkeys deduplication — preserves first occurrence order.
        let mut seen = HashSet::new();
        let deps_dedup: Vec<usize> = dependencies.into_iter().filter(|d| seen.insert(*d)).collect();
        linked.push(IntentAtom {
            atom_id: atom.atom_id,
            start: atom.start,
            end: atom.end,
            text: atom.text.clone(),
            kind: atom.kind.clone(),
            speaker: atom.speaker.clone(),
            dependencies: deps_dedup,
            hard_required: atom.hard_required,
        });
    }

    // Sort unsupported list (Python: `sorted(set(unsupported))`).
    let mut unsup_set: Vec<String> = unsupported.into_iter().collect();
    unsup_set.sort();
    unsup_set.dedup();

    (linked, unsup_set)
}
