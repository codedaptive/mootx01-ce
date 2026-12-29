use genius_locus_kit::EstateCatalog;
use genius_locus_kit_migrations::FlatLayoutMigration;
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;

use super::flat_layout_step::flat_layout_step;
use super::{with_resident_serving, EstateStep, PlatformDaemon, StepCause, StepRefusal, UpgradeFailure};

pub(crate) fn run_pre_catalog_estate_steps(now_ms: i64) -> Result<(), String> {
    if !FlatLayoutMigration::pending(&EstateCatalog::configuration_directory()) {
        return Ok(());
    }
    with_resident_serving(true, None, "estate layout migration", &PlatformDaemon, || {
        let (line, result) = flat_layout_step(&mint_schema_upgrade_admission(), now_ms);
        println!("{line}");
        result
    })
    .unwrap_or(Err(StepCause::Refused(StepRefusal::Quiesce)))
    .map_err(|cause| UpgradeFailure::EstateStep { step: EstateStep::FlatLayoutAdoption, cause }.to_string())
}
