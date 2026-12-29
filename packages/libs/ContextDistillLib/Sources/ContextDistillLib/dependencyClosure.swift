// Intent-span selection layer (distill_plus_converter.py): the dependency closure of selected atoms.

import Foundation

// MARK: - dependencyClosure

/// Returns the transitive dependency closure of `initial` atom IDs.
///
/// Mirrors Python's ``_dependency_closure``.
public func dependencyClosure(
    atomByID: [Int: IntentAtom],
    initial: Set<Int>
) -> Set<Int> {
    var closure = initial
    var stack = Array(initial)
    while !stack.isEmpty {
        let id = stack.removeLast()
        guard let atom = atomByID[id] else { continue }
        for dep in atom.dependencies where !closure.contains(dep) {
            closure.insert(dep)
            stack.append(dep)
        }
    }
    return closure
}
