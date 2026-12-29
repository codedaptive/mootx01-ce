use super::*;

/// A private file the pass could not restrict, and why.
#[derive(Debug)]
pub(crate) struct OwnerOnlyFileFailure {
    pub path: PathBuf,
    pub source: io::Error,
}
impl fmt::Display for OwnerOnlyFileFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.source)
    }
}
