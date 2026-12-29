// Trait+ScratchDirectoryTrait.swift: the `.scratchDirectory` spelling of ScratchDirectoryTrait.

import Testing

extension Trait where Self == ScratchDirectoryTrait {
    /// One scratch directory per test case, removed when the test ends.
    static var scratchDirectory: Self { Self() }
}
