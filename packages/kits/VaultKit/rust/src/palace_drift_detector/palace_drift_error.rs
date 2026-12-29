/// Error surfaced when the tools/list payload itself cannot be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PalaceDriftError {
    UnreadableToolsList,
}

impl std::fmt::Display for PalaceDriftError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "unreadable tools/list payload")
    }
}

impl std::error::Error for PalaceDriftError {}
