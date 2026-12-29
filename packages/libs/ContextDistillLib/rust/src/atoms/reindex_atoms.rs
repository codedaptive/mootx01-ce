//! `reindex_atoms`: atom ids and dependencies renumbered in source order.

use std::collections::{HashMap, HashSet};
use super::intent_atom::IntentAtom;

/// Shift atom IDs and dependency IDs by `offset`.
///
/// Mirrors Python `_reindex_atoms(atoms, offset=0, dependency_map=None,
/// hard_ids=None)`.
pub fn reindex_atoms(
    atoms: &[IntentAtom],
    offset: usize,
    dependency_map: Option<&HashMap<usize, Vec<usize>>>,
    hard_ids: Option<&HashSet<usize>>,
) -> Vec<IntentAtom> {
    let empty_map = HashMap::new();
    let empty_set = HashSet::new();
    let dep_map = dependency_map.unwrap_or(&empty_map);
    let hard_set = hard_ids.unwrap_or(&empty_set);

    atoms.iter().map(|atom| {
        let new_id = atom.atom_id + offset;
        let dependencies = dep_map
            .get(&atom.atom_id)
            .cloned()
            .unwrap_or_else(|| atom.dependencies.clone());
        IntentAtom {
            atom_id: new_id,
            start: atom.start,
            end: atom.end,
            text: atom.text.clone(),
            kind: atom.kind.clone(),
            speaker: atom.speaker.clone(),
            dependencies: dependencies.iter().map(|d| d + offset).collect(),
            hard_required: atom.hard_required || hard_set.contains(&atom.atom_id),
        }
    }).collect()
}
