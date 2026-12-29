/// An extractor that loads its model after the runtime manager's load
/// returns (a worker process, or an engine compiled on first use), and counts
/// those loads. After a generation in which the count changed, the runtime
/// backend verifies the package's files against the descriptor again, so the
/// files the manager verified before the load are the files that loaded.
public protocol RuntimeLoadCounting: Sendable {
    /// Model loads so far.
    func loadGeneration() async -> UInt64
}
