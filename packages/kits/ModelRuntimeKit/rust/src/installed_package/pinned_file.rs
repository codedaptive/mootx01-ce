/// One pinned file: a package-relative path, its sha256 and its size.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinnedFile { pub path: String, pub sha256: String, pub bytes: i64 }
