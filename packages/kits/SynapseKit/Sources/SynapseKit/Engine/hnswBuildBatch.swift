/// Rows per batch of the parallel bulk build (`HNSWIndex.buildBulk`).
///
/// FIXED, never derived from the machine or the thread count: the batch
/// boundaries are part of the graph's definition (which rows meet each other
/// through the frozen graph and which through the exact in-batch scan), so a
/// batch size that varied with the core count would vary the graph. 256 keeps
/// the exact in-batch scan small (on average 128 extra distances per row,
/// against the thousands an efConstruction=100 search computes) while giving
/// every worker many rows per batch.
public let hnswBuildBatch: Int = 256
