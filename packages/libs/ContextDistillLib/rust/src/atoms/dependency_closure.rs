//! `dependency_closure`: an atom set closed over its dependencies.

use std::collections::{HashMap, HashSet};
use super::intent_atom::IntentAtom;

/// Compute the transitive dependency closure of a set of atom IDs.
///
/// Mirrors Python `_dependency_closure(atom_by_id, initial)`.
pub fn dependency_closure(atom_by_id: &HashMap<usize, &IntentAtom>, initial: HashSet<usize>) -> HashSet<usize> {
    let mut closure = initial;
    let mut stack: Vec<usize> = closure.iter().copied().collect();
    while let Some(id) = stack.pop() {
        if let Some(atom) = atom_by_id.get(&id) {
            for &dep in &atom.dependencies {
                if closure.insert(dep) {
                    stack.push(dep);
                }
            }
        }
    }
    closure
}
