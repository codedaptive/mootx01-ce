//! `append_exact_atom`: one exact-span atom appended to the atom list.

use super::intent_atom::IntentAtom;

/// Append a new atom to `atoms` and return a reference-counted copy.
///
/// Mirrors Python `_append_exact_atom(atoms, source, start, end, kind,
/// speaker=None, dependencies=(), hard_required=False)`.
///
/// The `text` field is extracted from `source_chars[start..end]`.
pub fn append_exact_atom(
    atoms: &mut Vec<IntentAtom>,
    source_chars: &[char],
    start: usize,
    end: usize,
    kind: &str,
    speaker: Option<&str>,
    dependencies: Vec<usize>,
    hard_required: bool,
) -> IntentAtom {
    let atom_id = atoms.len();
    let text: String = source_chars[start..end].iter().collect();
    let atom = IntentAtom {
        atom_id,
        start,
        end,
        text,
        kind: kind.to_string(),
        speaker: speaker.map(|s| s.to_string()),
        dependencies,
        hard_required,
    };
    atoms.push(atom.clone());
    atom
}
