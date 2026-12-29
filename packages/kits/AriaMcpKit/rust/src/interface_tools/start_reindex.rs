//! `start_reindex`: schedule the asynchronous reindex for one estate.
use crate::estate_registry::OpenEstate;

use super::reindex_launch::ReindexLaunch;
use super::start_reindex_signalling::start_reindex_signalling;

/// Schedule the source-faithful asynchronous reindex for one admitted estate.
/// A spawn failure is non-fatal and the request is still acknowledged: the
/// rebuild span the worker would have closed is closed here
/// instead, so the estate does not read as rebuilding with no worker running.
pub fn start_reindex(open: &OpenEstate, now: i64) -> Result<ReindexLaunch, String> {
    start_reindex_signalling(open, now, None)
}
