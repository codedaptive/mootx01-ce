//! `default_build_threads`: worker threads for a production bulk build.

/// Worker threads for a production bulk build: every core the OS reports.
///
/// Only speed depends on this value. `build_bulk` produces the identical graph
/// at any thread count (see its determinism argument).
pub fn default_build_threads() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
}
