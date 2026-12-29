use super::v2_contradiction_cache_error::V2ContradictionCacheError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2ContradictionHuntError {
    Source(String),
    Cache(V2ContradictionCacheError),
}
