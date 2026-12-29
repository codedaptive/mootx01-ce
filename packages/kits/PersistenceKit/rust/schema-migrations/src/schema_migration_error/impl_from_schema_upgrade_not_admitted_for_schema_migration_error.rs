use crate::{SchemaMigrationError, SchemaUpgradeNotAdmitted};

impl From<SchemaUpgradeNotAdmitted> for SchemaMigrationError {
    fn from(error: SchemaUpgradeNotAdmitted) -> Self {
        Self::NotAdmitted(error)
    }
}
