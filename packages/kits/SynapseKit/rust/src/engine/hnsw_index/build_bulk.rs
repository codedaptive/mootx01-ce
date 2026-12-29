//! `HNSWIndex::build_bulk`: the parallel, deterministic bulk build.

use super::*;

impl HNSWIndex {
    // MARK: - Bulk build (parallel, deterministic)

    /// Build a fresh graph from `items` in the given order, in parallel.
    ///
    /// The graph is cleared first (the RNG state is kept, as `clear` keeps
    /// it). `items` are (item_id, model_id, vector) in the caller's build
    /// order; the bulk callers pass the content-stable order (B-13b). An
    /// item_id that appears more than once keeps its LAST occurrence, at that
    /// position — the row a sequence of upserting `insert`s would leave live.
    /// A vector whose dimension differs from the first admitted vector is
    /// skipped, as `insert` skips it.
    ///
    /// # Scheme
    ///
    /// Rows are linked in fixed batches of `HNSW_BUILD_BATCH`. For each batch:
    ///
    /// 0. ADMIT (sequential, row order): assign each row its level from the
    ///    index RNG, store its vector, norm and hash. Admitted rows have no
    ///    edges yet, so the graph reachable from the entry point is exactly
    ///    the graph as it stood at the batch start (the FROZEN graph).
    /// 1. PLAN (parallel, one task per row): descend the frozen graph from
    ///    the frozen entry point and run the efConstruction search at every
    ///    layer the row reaches, exactly as `insert` does. Add every EARLIER
    ///    row of the same batch as an exact candidate at each layer both rows
    ///    reach (those rows are invisible to the frozen graph). Cut each layer
    ///    to its cap by the (dist, vec_hash, item_id) truncation order. The
    ///    result is the row's forward neighbour list per layer.
    /// 2. LINK (sequential, row order): write each row's forward lists,
    ///    promote the entry point when a row's level exceeds the current top
    ///    layer, and record a back-edge proposal (target, layer, row) for every
    ///    forward edge, in row order.
    /// 3. BACK-EDGES (parallel, one task per (target, layer)): apply that
    ///    target's proposals in row order to its list — append under the cap,
    ///    otherwise the same evict-the-weakest shrink `insert` performs.
    ///    Write the new lists back sequentially.
    ///
    /// # Why it is deterministic
    ///
    /// Every input to a parallel task is fixed before the task starts and no
    /// task writes shared state: PLAN reads the frozen graph plus the batch's
    /// admitted vectors and hashes; BACK-EDGES reads the lists written by LINK
    /// and the stored vectors. Each task's output depends only on its own index
    /// and lands in that index's slot (`parallel_map`), and every write to the
    /// graph happens in the sequential steps in a fixed row order. Distances
    /// are plain index-order f32 sums and ties are broken by content hash and
    /// item_id. So the same rows in the same order give the same graph on
    /// every run and at every thread count, including 1. Back-edge proposals
    /// for one (target, layer) are applied in row order, which is the order a
    /// one-row-at-a-time link would apply them; targets are independent of
    /// each other because a shrink reads only the target's own list.
    ///
    /// The batch graph differs from the one-row-at-a-time `insert` graph: a
    /// row finds the batch's earlier rows by exact scan instead of through
    /// their edges. Recall against brute force is the quality bar (pinned by
    /// the bulk recall test and the rebuild benchmark).
    ///
    /// - Parameters:
    ///   - items: (item_id, model_id, vector) rows in build order.
    ///   - threads: worker threads; 1 runs every stage inline. The graph does
    ///     not depend on this value.
    pub fn build_bulk(&mut self, items: Vec<(String, String, Vec<f32>)>, threads: usize) {
        self.clear();
        // Last occurrence of each item_id wins (upsert semantics).
        let keep: Vec<bool> = {
            let mut last: std::collections::HashMap<&str, usize> =
                std::collections::HashMap::with_capacity(items.len());
            for (i, it) in items.iter().enumerate() {
                last.insert(it.0.as_str(), i);
            }
            items.iter().enumerate().map(|(i, it)| last[it.0.as_str()] == i).collect()
        };
        let threads = threads.max(1);
        let mut batch: Vec<(String, String, Vec<f32>)> = Vec::with_capacity(HNSW_BUILD_BATCH);
        for (item, kept) in items.into_iter().zip(keep) {
            if !kept {
                continue;
            }
            batch.push(item);
            if batch.len() == HNSW_BUILD_BATCH {
                self.link_batch(std::mem::take(&mut batch), threads);
            }
        }
        if !batch.is_empty() {
            self.link_batch(batch, threads);
        }
    }
}
