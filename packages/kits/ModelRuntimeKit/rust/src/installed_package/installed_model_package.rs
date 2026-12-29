use super::PinnedFile;

/// The installed-package record. See the `installed_package` module documentation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstalledModelPackage {
    pub id: String,
    pub kind: String,
    pub runtime: String,
    /// The sha256 of the release tarball the package was extracted from; a
    /// re-install of the same tarball is a no-op.
    pub archive_sha256: String,
    pub weights_id: String,
    /// Sorted by path.
    pub files: Vec<PinnedFile>,
}
