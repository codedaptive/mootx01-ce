use genius_locus_kit::EstateRecord;

use super::schema_step_operations::schema_step_outcome_of;
use super::schema_step_outcome::SchemaStepOutcome;
use super::schema_step_recorder::{record_schema_steps, SchemaStepOperation};
use super::{execute_estate_step, EstateStep};

pub fn upgrade_chain_step_operations(
    record: &EstateRecord,
    now_ms: i64,
) -> (SchemaStepOutcome, Vec<SchemaStepOperation>) {
    let (result, steps) = record_schema_steps(|| {
        [EstateStep::Schema, EstateStep::MatrixRecords, EstateStep::RefreshManifest]
            .into_iter()
            .try_for_each(|step| execute_estate_step(record, step, now_ms))
    });
    (schema_step_outcome_of(result), steps)
}
