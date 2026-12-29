use std::path::PathBuf;

/// An `estate.pid` marker the host writes on start and removes on stop.
///
/// The caller decides both the path and the exact bytes, so the host does not
/// know the marker's format. Only a `Host`-owned host writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstatePidMarker {
    /// Where the marker file is written.
    pub path: PathBuf,
    /// The exact contents written to `path`.
    pub contents: String,
}
