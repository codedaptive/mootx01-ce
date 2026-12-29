use persistence_kit_schema_migrations::{SchemaUpgradeAdmission, SchemaUpgradeNotAdmitted};

pub(crate) fn require_schema_upgrade_admission(
    admission: Option<&SchemaUpgradeAdmission>,
) -> Result<SchemaUpgradeAdmission, SchemaUpgradeNotAdmitted> {
    admission.copied().ok_or(SchemaUpgradeNotAdmitted)
}
