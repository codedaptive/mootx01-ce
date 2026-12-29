import SubstrateTypes

/// One packed-domain stamping step for caller-owned and estate chunk clocks, and the one
/// seam through which a chunk stamp is allocated.
///
/// Negative instants clamp to zero. The generator's logical field is wider than the
/// persisted 16-bit packed field, so the step carries to (physical + 1, 0) whenever the
/// logical count leaves [0, 0xFFFF], retaining the new state for the next send. The
/// packed `chunks.hlc` value stays the de-duplication key, so a stamp never leaves that
/// range. The lower bound matters: `HLCGenerator` accepts any Int32 logical count, so a
/// caller-owned generator may hold a negative one, and a negative count is not a stamp.
///
/// Throws `CorpusKitError.counterExhausted`, with the generator unchanged, when the
/// generator itself has no successor (at (Int64.max, Int32.max)) or when the carry needs
/// physical time past Int64.max; a retry is refused the same way.
func sendPackedHLC(_ generator: inout HLCGenerator, now: Int64) throws -> HLC {
    var next = generator
    let stamp = try sendHLC(&next, now: max(0, now))
    guard stamp.logicalCount < 0 || stamp.logicalCount > 0xFFFF else {
        generator = next
        return stamp
    }
    guard stamp.physicalTime < Int64.max else { throw CorpusKitError.counterExhausted }
    let carried = HLC(physicalTime: stamp.physicalTime + 1, logicalCount: 0, nodeID: generator.nodeID)
    generator = HLCGenerator(nodeID: generator.nodeID, lastPhysical: carried.physicalTime, lastLogical: 0)
    return carried
}
