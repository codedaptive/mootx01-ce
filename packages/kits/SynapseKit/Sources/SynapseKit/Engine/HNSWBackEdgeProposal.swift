/// One back-edge proposal recorded by the bulk build's LINK stage: `newIdx`
/// selected `target` as a neighbour at `layer`. `seq` is the recording order,
/// the tie key that keeps one target's proposals in row order after sorting.
struct HNSWBackEdgeProposal: Sendable {
    let target: Int32
    let layer: Int
    let newIdx: Int32
    let seq: Int
}
