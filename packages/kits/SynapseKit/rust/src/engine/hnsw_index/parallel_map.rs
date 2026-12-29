//! `parallel_map`: index-ordered results from scoped worker threads.

/// Run `f(0..n)` on up to `threads` scoped worker threads and return the
/// results in INDEX order.
///
/// Worker `w` takes indices w, w + workers, w + 2·workers, … (static striping,
/// no shared counter). Each result is written to its own index, so the output
/// is the same Vec whatever the thread count or the order threads finish in.
/// `f` must read only state that no worker mutates; every caller passes a
/// closure over `&HNSWIndex`.
pub(super) fn parallel_map<T: Send, F: Fn(usize) -> T + Sync>(n: usize, threads: usize, f: F) -> Vec<T> {
    if threads <= 1 || n < 2 {
        return (0..n).map(f).collect();
    }
    let workers = threads.min(n);
    let mut out: Vec<Option<T>> = (0..n).map(|_| None).collect();
    std::thread::scope(|scope| {
        let f = &f;
        let handles: Vec<_> = (0..workers)
            .map(|w| {
                scope.spawn(move || {
                    (w..n).step_by(workers).map(|i| (i, f(i))).collect::<Vec<(usize, T)>>()
                })
            })
            .collect();
        for h in handles {
            for (i, v) in h.join().expect("HNSW bulk-build worker panicked") {
                out[i] = Some(v);
            }
        }
    });
    out.into_iter()
        .map(|v| v.expect("parallel_map: every index is produced exactly once"))
        .collect()
}
