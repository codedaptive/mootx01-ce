use corpus_kit::CorpusKitError;
use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;
use std::fmt;

/// Admission or corpus failure while upgrading a stored schema.
#[derive(Debug)]
pub enum CorpusSchemaUpgradeError {
    NotAdmitted(SchemaUpgradeNotAdmitted),
    Corpus(CorpusKitError),
}

impl From<SchemaUpgradeNotAdmitted> for CorpusSchemaUpgradeError {
    fn from(error: SchemaUpgradeNotAdmitted) -> Self {
        Self::NotAdmitted(error)
    }
}

impl From<CorpusKitError> for CorpusSchemaUpgradeError {
    fn from(error: CorpusKitError) -> Self {
        Self::Corpus(error)
    }
}

impl fmt::Display for CorpusSchemaUpgradeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAdmitted(error) => error.fmt(f),
            Self::Corpus(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for CorpusSchemaUpgradeError {}
