import SubstrateTypes

extension Engram {
    /// Construct an engram from four 64-bit blocks. The blocks
    /// carry different aspects of similarity (bitmap, lattice,
    /// lineage+temporal, channel+source) but product code treats
    /// the engram opaquely.
    public init(blocks b0: UInt64, _ b1: UInt64, _ b2: UInt64, _ b3: UInt64) {
        self.init(block0: b0, block1: b1, block2: b2, block3: b3)
    }
}
