//! `classify_contents_in_parallel`: FDC anchors for many contents over a bounded worker pool.

/// Classify each content/kind pair to its FDC anchor across a bounded worker
/// pool, returning anchors in the SAME order as `inputs`.
// pub(crate): the v2 data-mobility lower calls this directly, to get the
// anchors themselves for its structured V2ReclassifyFdcReport.
///
/// Used by the reclassify scan to parallelize its one expensive step (running
/// content through the v4 classifier + semantic ranker). `eidetic_lib::lookup_no_record_with_kind` is a pure function of its arguments
/// over the pinned artifacts and is thread-safe for concurrent calls — the
/// no-record seam skips the shared novel-token cache write, and the reference
/// tables / ranker / Q-ID-closure memo it reads are read-only after init or
/// lock-guarded — so classifying in parallel yields the exact anchor each
/// content would produce serially, regardless of scheduling.
///
/// Bounded to the available core count via `std::thread::scope` over contiguous
/// chunks (no external dependency, so the `--offline` / `--locked` app builds
/// are unaffected). Each worker owns a disjoint output slice; contiguous
/// chunking of the input and output in lockstep preserves index order, so the
/// caller's serial audited-write phase sees the identical scan order.
pub(crate) fn classify_contents_in_parallel(
    inputs: &[(&str, lattice_lib::FdcContentKind)],
) -> Vec<eidetic_lib::Anchor> {
    let n = inputs.len();
    if n == 0 {
        return Vec::new();
    }
    let workers = std::thread::available_parallelism()
        .map(|c| c.get())
        .unwrap_or(1)
        .min(n);
    if workers <= 1 {
        return inputs
            .iter()
            .map(|(content, kind)| eidetic_lib::lookup_no_record_with_kind(content, *kind))
            .collect();
    }

    // Pre-size the output so workers write disjoint index ranges. The classify
    // is order-independent, so contiguous chunking preserves order: out[i] is
    // the anchor for contents[i].
    let mut results: Vec<Option<eidetic_lib::Anchor>> = (0..n).map(|_| None).collect();
    let chunk = n.div_ceil(workers);
    std::thread::scope(|scope| {
        for (out_chunk, in_chunk) in results.chunks_mut(chunk).zip(inputs.chunks(chunk)) {
            scope.spawn(move || {
                for (slot, (content, kind)) in out_chunk.iter_mut().zip(in_chunk.iter()) {
                    *slot = Some(eidetic_lib::lookup_no_record_with_kind(content, *kind));
                }
            });
        }
    });
    results
        .into_iter()
        .map(|a| a.expect("every slot classified exactly once"))
        .collect()
}
