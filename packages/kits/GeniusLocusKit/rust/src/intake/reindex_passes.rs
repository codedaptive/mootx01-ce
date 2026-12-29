/// The most passes one plan runs, the same 1000-pass ceiling as Swift's
/// `enqueueMissingInPasses`: at the 10,000 default per-pass limit one plan
/// covers 10M drawers, and drawers past that are left for a later sweep.
const MAX_REINDEX_PASSES: usize = 1000;

/// The passes over `jobs`: slices of at most `per_pass`, at most
/// `MAX_REINDEX_PASSES` of them.
pub(super) fn reindex_passes<T>(jobs: &[T], per_pass: usize) -> impl Iterator<Item = &[T]> {
    jobs.chunks(per_pass).take(MAX_REINDEX_PASSES)
}

#[cfg(test)]
#[path = "reindex_passes_tests.rs"]
mod tests;
