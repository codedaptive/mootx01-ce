use super::StalePlaintextDeclarationError;

impl std::fmt::Display for StalePlaintextDeclarationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InsideInstallTree(error) => write!(formatter, "{error}"),
            Self::PostureRefused(mismatch) => write!(formatter, "{mismatch}"),
            Self::KeyProvisionFailed(error) => formatter.write_str(error),
            Self::ManifestWriteFailedKeyKept(error) => write!(formatter,
                "{error}. The encrypted manifest was not written; the estate's key was kept, and running `mootx01 install` again does not make another."),
            Self::ManifestWriteFailedWithoutKey(error) => write!(formatter,
                "{error}. The estate was not switched to encrypted; no key was provided, and running `mootx01 install` again retries."),
        }
    }
}
