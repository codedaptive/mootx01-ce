import Foundation

/// Sentinel stored in `HNSWIndex.norms` for a node with no usable vector: a
/// placeholder tombstone from `loadFromGraphRows`, or a persisted node whose
/// byte length disagrees with the graph's stride. Such a node's flat slot holds
/// zeros; the distance function returns the 1.0 fallback for it and `compact`
/// drops it. A real norm is a square root, never negative, so -1 cannot collide
/// with one.
let hnswNoVectorNorm: Float = -1

/// Euclidean norm of `v`: the Float sum of squares in index order, then the
/// square root.
///
/// This is the ONE place a norm is computed. It runs once per node at node
/// creation (stored in `HNSWIndex.norms`) and once per probe per search or
/// insert, never inside a distance call. The fixed index-order summation is
/// what makes a stored norm equal a per-call recomputation bit for bit.
func hnswVectorNorm<C: Collection>(_ v: C) -> Float where C.Element == Float {
    var sq: Float = 0
    for x in v { sq += x * x }
    return sq.squareRoot()
}

/// Neighbour cap at layer `lc`: M0 at the base layer, M above it.
func hnswLayerCap(_ lc: Int) -> Int { lc == 0 ? hnswM0 : hnswM }

/// Pack Float values as IEEE-754 little-endian bytes (VectorPayload byte order).
func hnswLEBytes(_ vector: [Float]) -> [UInt8] {
    var bytes = [UInt8](repeating: 0, count: vector.count * 4)
    for (i, f) in vector.enumerated() {
        let bits = f.bitPattern
        bytes[i * 4]     = UInt8(bits        & 0xFF)
        bytes[i * 4 + 1] = UInt8((bits >> 8)  & 0xFF)
        bytes[i * 4 + 2] = UInt8((bits >> 16) & 0xFF)
        bytes[i * 4 + 3] = UInt8((bits >> 24) & 0xFF)
    }
    return bytes
}

/// Decode one IEEE-754 LE float32 from a byte array at float index `i`.
func hnswFloatFromBytes(_ bytes: [UInt8], at i: Int) -> Float {
    let base = i * 4
    let bits = UInt32(bytes[base])
        | (UInt32(bytes[base + 1]) << 8)
        | (UInt32(bytes[base + 2]) << 16)
        | (UInt32(bytes[base + 3]) << 24)
    return Float(bitPattern: bits)
}
