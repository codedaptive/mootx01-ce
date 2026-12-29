//! `HnswInstallSite`: the test-only float-index install interleave sites.

/// The three places `VectorStore` installs a float-lane index under the
/// SPEC B-13h install guard, as named by its test-only install interleave
/// seam: a bulk HNSW rebuild, the query-path load of a persisted HNSW
/// topology, and the query-path build of the exact `FloatBruteForceIndex`.
#[cfg(test)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum HnswInstallSite {
    /// One rebuild attempt (`rebuild_hnsw_index_attempt`): a standalone
    /// `rebuild_hnsw_index`, or each attempt a swap makes.
    Rebuild,
    /// The query-path load of a persisted topology.
    Load,
    /// The query-path build of the exact float index
    /// (`ensure_float_index_built_locked`).
    ExactBuild,
}
