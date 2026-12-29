//! `HNSW_EF_SEARCH`: the HNSW beam width during search.

/// Beam width during search. Higher = better recall, slower query.
/// The default is 50 candidates; a wider beam trades query time for recall.
pub const HNSW_EF_SEARCH: usize = 50;
