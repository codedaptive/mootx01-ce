use super::{EstateFormatVersion, MigrationRequiredCause};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstateFormatError {
    MigrationRequired {
        current: EstateFormatVersion,
        cause: MigrationRequiredCause,
    },
    BelowCompiledFloor {
        found: EstateFormatVersion,
        floor: EstateFormatVersion,
    },
    Unsupported {
        found: EstateFormatVersion,
        current: EstateFormatVersion,
    },
    Storage(String),
}
