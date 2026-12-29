use persistence_kit_schema_migrations::mint_schema_upgrade_admission;

use super::flat_layout_step::flat_layout_step;
use super::{FlatLayoutStepOutcome, StepCause, StepRefusal};

pub fn flat_layout_step_report(now_ms: i64) -> (String, FlatLayoutStepOutcome) {
    let (line, result) = flat_layout_step(&mint_schema_upgrade_admission(), now_ms);
    let outcome = match result {
        Ok(()) => FlatLayoutStepOutcome::Done,
        Err(StepCause::Refused(StepRefusal::FlatLayoutConflict { .. })) => FlatLayoutStepOutcome::LayoutConflict,
        Err(StepCause::Refused(StepRefusal::FlatLayoutKeyConflict { .. })) => FlatLayoutStepOutcome::KeyConflict,
        Err(StepCause::Owner { .. }) => FlatLayoutStepOutcome::OwnerError,
        Err(other) => FlatLayoutStepOutcome::Other(format!("{other:?}")),
    };
    (line, outcome)
}
