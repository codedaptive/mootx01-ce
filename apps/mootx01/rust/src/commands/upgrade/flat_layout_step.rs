use std::path::Path;

use genius_locus_kit::EstateCatalog;
use genius_locus_kit_migrations::{FlatLayoutMigration, FlatLayoutOutcome, FlatLayoutReclaimOutcome};
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;

use super::{StepCause, StepRefusal, StepResult};

const OWNER: &str = "mootx01-upgrade";

pub(super) fn flat_layout_step(admission: &SchemaUpgradeAdmission, now_ms: i64) -> (String, StepResult) {
    match adopt(&EstateCatalog::configuration_directory(), admission, now_ms) {
        Ok(line) => (line, Ok(())),
        Err(StepCause::Refused(refusal)) => {
            (format!("  ✗ estate layout: {refusal}."), Err(StepCause::Refused(refusal)))
        }
        Err(cause) => (
            format!("  ✗ estate layout migration failed: {cause}\n    Completed moves remain in place. Run the command again to resume."),
            Err(cause),
        ),
    }
}

fn adopt(configuration: &Path, admission: &SchemaUpgradeAdmission, now_ms: i64) -> Result<String, StepCause> {
    let catalog = EstateCatalog::create().map_err(StepCause::owner_display)?;
    let record = catalog
        .record_named(EstateCatalog::DEFAULT_NAME)
        .ok_or(StepCause::Refused(StepRefusal::DefaultEstateMissing))?;
    let moved = FlatLayoutMigration::run(configuration, record, Some(admission)).map_err(StepCause::owner_display)?;
    let outcome = match moved {
        FlatLayoutOutcome::Refused { .. } => {
            FlatLayoutMigration::reclaim_default_slot(configuration, record, Some(admission), OWNER, now_ms, None)
                .map_err(StepCause::owner_display)?
        }
        moved => FlatLayoutReclaimOutcome::Moved(moved),
    };
    match outcome {
        FlatLayoutReclaimOutcome::Moved(FlatLayoutOutcome::Moved { .. }) => Ok(format!(
            "  ✓ estate layout: flat estate moved from {} into the default estate's directory",
            configuration.display()
        )),
        FlatLayoutReclaimOutcome::Moved(FlatLayoutOutcome::NothingToMove) => Ok("  ✓ estate layout: adopted".into()),
        FlatLayoutReclaimOutcome::Moved(FlatLayoutOutcome::Refused { flat, catalog }) => {
            Err(StepCause::Refused(StepRefusal::FlatLayoutConflict { flat, catalog, reason: None }))
        }
        FlatLayoutReclaimOutcome::Moved(FlatLayoutOutcome::RefusedKeyConflict { destination }) => {
            Err(StepCause::Refused(StepRefusal::FlatLayoutKeyConflict { destination }))
        }
        FlatLayoutReclaimOutcome::Reclaimed { retired, moved } => Ok(format!(
            "  ✓ estate layout: the catalog estate held only the product's charter hints; retired {} file(s) and moved {} file(s) from {} into {}",
            retired.len(), moved.len(), configuration.display(), record.directory.display()
        )),
        FlatLayoutReclaimOutcome::Refused { flat, catalog, reason } => {
            Err(StepCause::Refused(StepRefusal::FlatLayoutConflict { flat, catalog, reason: Some(reason) }))
        }
    }
}
