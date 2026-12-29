//! `CycleStage`: which resident cycle an admitted cycle body runs.

/// The resident cycle an admitted cycle body runs, as the service's test hook
/// sees it before the body starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CycleStage {
    /// The startup resync `start` runs before it begins watching.
    StartupResync,
    /// One vault poll: the watcher tick or a manual vault check.
    VaultCheck,
    /// One estate push: the estate-poll timer or a manual export.
    EstateExport,
}
