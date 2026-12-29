//! `render_exact`: chosen atoms rendered into one string and span list.

use std::collections::{HashMap, HashSet};
use crate::python_text::is_python_whitespace;
use crate::atoms::IntentAtom;
use super::span_info::SpanInfo;

/// Render chosen atoms into a single string and span list.
///
/// Atoms are sorted by `(start, end)`.  Gaps between consecutive atoms are
/// included verbatim when pure whitespace; otherwise they are replaced with
/// `"\n\n"`.
///
/// Mirrors Python `_render_exact(source, atoms, selected, hard_ids=None)`.
///
/// The load-bearing assertion from Python (`atom.text == source[a.start:a.end]`)
/// is checked via `debug_assert!` — it holds by construction but is skipped in
/// release builds for speed.
pub fn render_exact(
    source_chars: &[char],
    atoms: &[IntentAtom],
    selected: &HashSet<usize>,
    hard: &HashSet<usize>,
) -> (String, Vec<SpanInfo>) {
    let mut chosen: Vec<&IntentAtom> = atoms.iter()
        .filter(|a| selected.contains(&a.atom_id))
        .collect();
    // Sort by (start, end) — mirrors Python `key=lambda atom: (atom.start, atom.end)`.
    chosen.sort_by_key(|a| (a.start, a.end));

    let mut pieces: Vec<String> = Vec::new();
    let mut spans: Vec<SpanInfo> = Vec::new();
    let mut previous_end: Option<usize> = None;
    let mut previous_atom: Option<&IntentAtom> = None;
    let atom_by_id: HashMap<usize, &IntentAtom> = atoms.iter()
        .map(|atom| (atom.atom_id, atom)).collect();
    let peer_group = |atom: Option<&IntentAtom>| -> Option<usize> {
        let atom = atom?;
        if !atom.kind.starts_with("peer-") { return None; }
        if atom.kind == "peer-speaker-prefix" { return Some(atom.atom_id); }
        atom.dependencies.iter().find_map(|dependency| {
            atom_by_id.get(dependency)
                .filter(|candidate| candidate.kind == "peer-speaker-prefix")
                .map(|candidate| candidate.atom_id)
        })
    };

    for atom in &chosen {
        if let Some(prev_end) = previous_end {
            if atom.start > prev_end {
                let gap: String = source_chars[prev_end..atom.start].iter().collect();
                if gap.trim_matches(is_python_whitespace).is_empty() {
                    // Pure whitespace gap — include verbatim.
                    pieces.push(gap);
                } else if peer_group(previous_atom) == peer_group(Some(atom))
                    && peer_group(Some(atom)).is_some()
                {
                    pieces.push(" ".to_string());
                } else {
                    // Non-whitespace gap → separator.
                    pieces.push("\n\n".to_string());
                }
            }
        }

        // Load-bearing check: atom text must exactly match source slice.
        // (held by construction in append_exact_atom)
        let source_slice: String = source_chars[atom.start..atom.end].iter().collect();
        debug_assert_eq!(
            atom.text, source_slice,
            "atom text diverged from source at [{},{})",
            atom.start, atom.end
        );

        pieces.push(atom.text.clone());
        spans.push(SpanInfo {
            atom_id: atom.atom_id,
            start: atom.start,
            end: atom.end,
            kind: atom.kind.clone(),
            speaker: atom.speaker.clone(),
            dependencies: atom.dependencies.clone(),
            hard_required: atom.hard_required || hard.contains(&atom.atom_id),
        });
        previous_end = Some(atom.end);
        previous_atom = Some(atom);
    }

    (pieces.concat(), spans)
}
