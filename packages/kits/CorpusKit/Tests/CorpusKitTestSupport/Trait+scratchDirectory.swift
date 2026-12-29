import Testing

extension Trait where Self == ScratchDirectoryTrait {
    /// One scratch directory per test case, removed when the case ends.
    public static var scratchDirectory: Self { Self() }
}
