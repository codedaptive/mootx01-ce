use crate::climb_from_upgrade_floor::climb_from_upgrade_floor;
use crate::upgrade_declaration::upgrade_declaration;
use crate::{upgrade_path, KGFactForeignKeyResolver,
    LocusKitSchemaUpgradeError, LocusKitSchemaUpgradeReport, SchemaUpgradePath, SUPPORTED_UPGRADE_FLOOR};
use locus_kit::error::LocusKitError;
use locus_kit::schema::{KIT_ID, SCHEMA_VERSION};
use persistence_kit::Storage;
use persistence_kit_schema_migrations::{migrate_schema, SchemaUpgradeAdmission, SchemaUpgradeNotAdmitted};

pub fn upgrade_locus_kit_schema(
    storage: &dyn Storage,
    admission: Option<&SchemaUpgradeAdmission>,
    resolver: &dyn KGFactForeignKeyResolver,
    through: i32,
) -> Result<LocusKitSchemaUpgradeReport, LocusKitSchemaUpgradeError> {
    let admission = admission.ok_or(LocusKitSchemaUpgradeError::NotAdmitted(SchemaUpgradeNotAdmitted))?;
    if !(19..=SCHEMA_VERSION).contains(&through) {
        return Err(LocusKitSchemaUpgradeError::LocusKit(LocusKitError::NotSupported(
            format!("LocusKit schema upgrade target {through} is not a ladder version"),
        )));
    }
    let stored = storage.current_schema_version_for(KIT_ID)?;
    let mut report = LocusKitSchemaUpgradeReport {
        stored_version: stored,
        reached_version: stored,
        hops_applied: Vec::new(),
        identity_backfill: None,
    };
    match upgrade_path(stored) {
        SchemaUpgradePath::Fresh if storage.has_no_tables()? => return Ok(report),
        SchemaUpgradePath::Fresh | SchemaUpgradePath::Unsupported { .. } => {
            return Err(LocusKitSchemaUpgradeError::LocusKit(LocusKitError::NotSupported(
                format!("LocusKit schema {stored} has no upgrade path"),
            )));
        }
        _ if stored >= through => return Ok(report),
        _ => {}
    }
    let target = upgrade_declaration(through);
    if stored == SUPPORTED_UPGRADE_FLOOR {
        report.identity_backfill = climb_from_upgrade_floor(storage, admission, resolver)?;
    }
    if through > 19 {
        migrate_schema(storage, &target, Some(admission))?;
    }
    report.reached_version = through;
    report.hops_applied = target.migrations.iter().map(|hop| hop.to_version)
        .filter(|&version| version > stored && version <= through).collect();
    Ok(report)
}
