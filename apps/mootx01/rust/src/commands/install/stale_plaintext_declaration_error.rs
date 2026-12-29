#[derive(Debug, PartialEq, Eq)]
pub(super) enum StalePlaintextDeclarationError {
    InsideInstallTree(genius_locus_kit::EstateCatalogError),
    PostureRefused(genius_locus_kit::EstatePostureMismatch),
    KeyProvisionFailed(String),
    ManifestWriteFailedKeyKept(String),
    ManifestWriteFailedWithoutKey(String),
}

impl StalePlaintextDeclarationError {
    pub(super) fn recovery_guidance(&self) -> &'static str {
        match self {
            Self::KeyProvisionFailed(detail) if detail.ends_with('.') => " Pass --no-encrypt if plaintext was intended.",
            Self::KeyProvisionFailed(_) => ". Pass --no-encrypt if plaintext was intended.",
            Self::InsideInstallTree(_) | Self::PostureRefused(_)
            | Self::ManifestWriteFailedKeyKept(_) | Self::ManifestWriteFailedWithoutKey(_) => "",
        }
    }
}
