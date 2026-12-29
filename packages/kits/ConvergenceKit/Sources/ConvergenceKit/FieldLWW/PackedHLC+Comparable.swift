/// Lexicographic ordering for PackedHLC: physicalTime first, then
/// logicalCount, then nodeID. Used by ColumnHLCMap.merge to pick the
/// highest HLC per column.
///
/// The Rust port derives its ordering from the same fields in the same
/// declaration order, so both ports agree on which HLC is higher (C-8).
extension PackedHLC: Comparable {
    public static func < (lhs: PackedHLC, rhs: PackedHLC) -> Bool {
        if lhs.physicalTime != rhs.physicalTime { return lhs.physicalTime < rhs.physicalTime }
        if lhs.logicalCount != rhs.logicalCount { return lhs.logicalCount < rhs.logicalCount }
        return lhs.nodeID < rhs.nodeID
    }
}
