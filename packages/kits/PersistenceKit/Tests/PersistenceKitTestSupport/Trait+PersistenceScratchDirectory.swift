// Trait+PersistenceScratchDirectory.swift

import Testing

extension Trait where Self == PersistenceScratchDirectoryTrait {
    /// A scratch directory of its own for each test case, removed when it ends.
    public static var persistenceScratchDirectory: Self { Self() }
}
