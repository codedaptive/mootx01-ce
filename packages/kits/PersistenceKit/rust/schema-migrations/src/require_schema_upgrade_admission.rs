use crate::{SchemaUpgradeAdmission, SchemaUpgradeNotAdmitted};

pub fn require_schema_upgrade_admission(
    admission: Option<&SchemaUpgradeAdmission>,
) -> Result<SchemaUpgradeAdmission, SchemaUpgradeNotAdmitted> {
    admission.copied().ok_or(SchemaUpgradeNotAdmitted)
}
