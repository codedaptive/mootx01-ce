// Intent-atom layer (distill_plus_converter.py): atom renumbering; mirrors _reindex_atoms.

import Foundation

// MARK: - reindexAtoms

/// Re-indexes atoms with an ID offset and optional dependency remapping.
///
/// Mirrors Python's ``_reindex_atoms``.
public func reindexAtoms(
    _ atoms: [IntentAtom],
    offset: Int = 0,
    dependencyMap: [Int: [Int]] = [:],
    hardIDs: Set<Int> = []
) -> [IntentAtom] {
    atoms.map { atom in
        let deps = (dependencyMap[atom.atomID] ?? atom.dependencies).map { $0 + offset }
        return IntentAtom(
            atomID: atom.atomID + offset,
            start: atom.start, end: atom.end,
            text: atom.text, kind: atom.kind, speaker: atom.speaker,
            dependencies: deps,
            hardRequired: atom.hardRequired || hardIDs.contains(atom.atomID)
        )
    }
}
