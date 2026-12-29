import SubstrateTypes

/// The chunk clock seed of an estate: the greatest (physical, logical) over
/// its stored chunk stamps and erasure stamps, as `selectChunkSeed` picks it,
/// with the estate's node 1. Including the erasure stamps is the clock floor
/// (S-218 item 4): no chunk stamped after an open is at or before an erasure
/// the estate holds. Nil for an estate with neither.
func chunkClockSeed(
    chunks: [(physical: Int64, logical: Int32)], erasures: [(physical: Int64, logical: Int32)]
) -> HLC? {
    selectChunkSeed(chunks + erasures)
        .map { HLC(physicalTime: $0.physical, logicalCount: $0.logical, nodeID: 1) }
}
