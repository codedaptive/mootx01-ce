use genius_locus_kit::estate_catalog::EstateCatalogError;
use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManifestRefreshError {
    NotAdmitted(SchemaUpgradeNotAdmitted),
    Catalog(EstateCatalogError),
    PostureMismatch(genius_locus_kit::EstatePostureMismatch),
}

impl std::fmt::Display for ManifestRefreshError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAdmitted(error) => error.fmt(f),
            Self::Catalog(error) => error.fmt(f),
            Self::PostureMismatch(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for ManifestRefreshError {}
