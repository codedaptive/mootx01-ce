//! `ReindexLaunch`: the typed receipt for a scheduled reindex.

/// Typed receipt for a scheduled reindex. The v1 renderer supplies prose over
/// this direct lower result; v2 consumes it without entering that renderer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReindexLaunch {
    Running,
}
