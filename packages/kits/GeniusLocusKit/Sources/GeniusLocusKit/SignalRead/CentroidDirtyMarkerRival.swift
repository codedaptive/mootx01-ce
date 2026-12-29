/// The token a test-seam rival writes to the centroid refresh checkpoint
/// between the dirty marker's read and its compare-and-swap: `.dirty` as the
/// span-encode drain (another dirty writer) does, `.clean` as a settle does.
internal enum CentroidDirtyMarkerRival: Sendable {
    case dirty, clean
}
