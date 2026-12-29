use genius_locus_kit::EstateRecord;

use super::schema_step_outcome::SchemaStepOutcome;
use super::schema_step_recorder::{record_schema_steps, SchemaStepOperation};
use super::step_result::StepResult;
use super::{execute_estate_step, EstateStep, StepCause, StepRefusal};

pub fn schema_step_operations(record: &EstateRecord, now_ms: i64) -> (SchemaStepOutcome, Vec<SchemaStepOperation>) {
    let (result, steps) = record_schema_steps(|| execute_estate_step(record, EstateStep::Schema, now_ms));
    (schema_step_outcome_of(result), steps)
}

pub(super) fn schema_step_outcome_of(result: StepResult) -> SchemaStepOutcome {
    match result {
        Ok(()) => SchemaStepOutcome::Done,
        Err(StepCause::Refused(StepRefusal::UnsupportedSchema { found })) => SchemaStepOutcome::UnsupportedSchema { found },
        Err(other) => SchemaStepOutcome::Other(format!("{other:?}")),
    }
}
