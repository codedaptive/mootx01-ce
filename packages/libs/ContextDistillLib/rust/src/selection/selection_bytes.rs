//! `selection_bytes`: UTF-8 size of the rendered selection.

use std::collections::HashSet;
use crate::python_text::is_python_whitespace;
use crate::atoms::IntentAtom;

/// Compute the UTF-8 byte size of the rendered output for `selected` atoms
/// (Python `_selection_bytes`).
///
/// Atoms are sorted by `start`. Gaps between consecutive atoms count verbatim
/// when they are pure whitespace, and as 2 bytes (`"\n\n"`) otherwise.
pub fn selection_bytes(source_chars: &[char], atoms: &[IntentAtom], selected: &HashSet<usize>) -> usize {
    let mut chosen: Vec<&IntentAtom> = atoms.iter()
        .filter(|a| selected.contains(&a.atom_id))
        .collect();
    chosen.sort_by_key(|a| a.start);

    if chosen.is_empty() {
        return 0;
    }

    // Sum atom UTF-8 sizes.
    let mut size: usize = chosen.iter().map(|a| a.text.len()).sum(); // UTF-8 bytes

    // Add gap sizes between consecutive chosen atoms.
    for window in chosen.windows(2) {
        let left = window[0];
        let right = window[1];
        // Gap as Python code-point slice.
        let gap: String = source_chars[left.end..right.start].iter().collect();
        if gap.trim_matches(is_python_whitespace).is_empty() {
            // Pure whitespace — include verbatim byte count.
            size += gap.len(); // UTF-8 byte length; the gap may hold non-ASCII Python whitespace (U+0085, U+3000)
        } else {
            // Non-whitespace gap → "\n\n" (2 bytes).
            size += 2;
        }
    }
    size
}
