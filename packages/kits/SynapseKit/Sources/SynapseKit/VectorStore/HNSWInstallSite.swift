/// The three places `VectorStore` installs a float-lane index under the
/// SPEC B-13h install guard, as named by its test-only install interleave
/// seam: a bulk HNSW rebuild attempt (`_rebuildHNSWIndexAttempt(for:)`), the
/// query-path load of a persisted HNSW topology, and the query-path build of
/// the exact `FloatBruteForceIndex` (`_buildFloatIndexIfAdmitted(modelID:)`).
/// Internal; tests reach it through `@testable import`.
enum HNSWInstallSite: Equatable, Sendable {
    /// One rebuild attempt (`_rebuildHNSWIndexAttempt(for:)`): a standalone
    /// `rebuildHNSWIndex(for:)`, or each attempt a swap makes.
    case rebuild
    /// The query-path load of a persisted topology.
    case load
    /// The query-path build of the exact float index.
    case exactBuild
}
