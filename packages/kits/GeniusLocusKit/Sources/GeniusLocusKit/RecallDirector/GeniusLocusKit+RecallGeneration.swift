// The recall mutation generation, read from outside the kit.

extension GeniusLocusKit {
    /// The recall mutation generation of `handle` (`bumpRecallGeneration`):
    /// 0 for an estate no write has bumped since its open, or one not open.
    /// A host compares two readings to see whether a write ran between them.
    public func recallGeneration(of handle: EstateHandle) -> UInt64 {
        recallGenerations[handle] ?? 0
    }
}
