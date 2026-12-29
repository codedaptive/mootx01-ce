use super::EstateFormatVersion;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MigrationRequiredCause {
    Unstamped,
    StorageLayout { stored: i32, required: i32 },
    FormatStamp { stored: EstateFormatVersion, required: EstateFormatVersion },
    KitSchema { kit: String, stored: i32, required: i32 },
}

impl std::fmt::Display for MigrationRequiredCause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unstamped => f.write_str(
                "estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped",
            ),
            Self::FormatStamp { stored, required } => write!(
                f,
                "estate format {stored} requires migration to {required}; run mootx01 upgrade with the estate stopped"
            ),
            Self::KitSchema { kit, stored, required } => write!(
                f,
                "{kit} schema {stored} requires migration to {required}; run mootx01 upgrade with the estate stopped"
            ),
            Self::StorageLayout { stored, required } => write!(
                f,
                "estate storage layout requires migration: persistence-kit-layout at {stored}, current {required}; run mootx01 upgrade with the estate stopped"
            ),
        }
    }
}

#[cfg(test)]
#[path = "migration_required_cause_tests.rs"]
mod tests;
