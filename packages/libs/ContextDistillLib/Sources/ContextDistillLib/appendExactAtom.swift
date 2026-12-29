// Intent-atom layer (distill_plus_converter.py): exact-atom append.

import Foundation

// MARK: - appendExactAtom

/// Appends an ``IntentAtom`` to `atoms` and returns it.
///
/// Mirrors Python's ``_append_exact_atom``.
@discardableResult
func appendExactAtom(
    _ atoms: inout [IntentAtom],
    scalars: [Unicode.Scalar],
    start: Int,
    end: Int,
    kind: String,
    speaker: String? = nil,
    dependencies: [Int] = [],
    hardRequired: Bool = false
) -> IntentAtom {
    let text = scalarsToString(scalars, start ..< end)
    let atom = IntentAtom(
        atomID: atoms.count,
        start: start,
        end: end,
        text: text,
        kind: kind,
        speaker: speaker,
        dependencies: dependencies,
        hardRequired: hardRequired
    )
    atoms.append(atom)
    return atom
}
