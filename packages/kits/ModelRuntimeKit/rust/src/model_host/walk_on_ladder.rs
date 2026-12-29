use std::fmt;
use crate::compile_ahead::{self, COMPILING_AHEAD_REASON, NOT_COMPILED_AT_USE_REASON};
use crate::process_policy::{gpu_barred, note_if_waiting, GPU_LOAD_BARRED};
use super::{note_missing_below, rung_reason, walk_pinned, ModelCompiledEntry, ModelComputeUnit, ModelPlacement, ModelPlacements, RungFailure, WalkFailure, WalkRule};

pub(crate) fn walk_on_ladder<T, E: fmt::Display>(
    model: &str,
    rule: WalkRule,
    absent: &[ModelComputeUnit],
    placements: &ModelPlacements,
    entry: impl Fn(ModelComputeUnit) -> ModelCompiledEntry,
    mut attempt: impl FnMut(ModelComputeUnit) -> Result<T, RungFailure<E>>,
) -> Result<(T, ModelPlacement), WalkFailure<E>> {
    if let Some(pin) = compile_ahead::pinned_unit() {
        return walk_pinned(model, &rule, absent, placements, pin, entry, attempt);
    }
    let capturing = compile_ahead::is_capturing_missing();
    let skip_reason = if capturing { COMPILING_AHEAD_REASON } else { NOT_COMPILED_AT_USE_REASON };
    let mut reasons: Vec<String> = Vec::new();
    let mut last: Option<E> = None;
    let mut tried_absent = false;
    let mut skipped = false;
    for unit in rule.start.fallback_order() {
        if absent.contains(&unit) {
            reasons.push(format!("{0}: no {0} backend in this port", unit.as_str()));
            continue;
        }
        if entry(unit) == ModelCompiledEntry::Missing {
            reasons.push(format!("{}: {}", unit.as_str(), skip_reason));
            compile_ahead::note_missing(unit);
            skipped = true;
            continue;
        }
        if gpu_barred(rule.refusal, unit, (rule.refused_in_process)()) {
            return Err(WalkFailure::Refused(GPU_LOAD_BARRED.into()));
        }
        match attempt(unit) {
            Ok(value) => {
                let placement = ModelPlacement {
                    model: model.to_string(), requested_unit: rule.start, unit,
                    fallback_reason: (!reasons.is_empty()).then(|| reasons.join("; ")),
                };
                placements.record(placement.clone());
                return Ok((value, placement));
            }
            Err(RungFailure::Refused(error)) if unit == ModelComputeUnit::NeuralEngine && note_if_waiting(rule.refusal, rule.note_refusal) => {
                return Err(WalkFailure::Refused(rung_reason(&error)));
            }
            Err(RungFailure::Absent(error)) => {
                reasons.push(format!("{}: {}", unit.as_str(), rung_reason(&error)));
                tried_absent = true;
            }
            Err(RungFailure::Asset(error)) if capturing && skipped => {
                note_missing_below(unit, absent, &entry);
                return Err(WalkFailure::Failed(error));
            }
            Err(RungFailure::Refused(error) | RungFailure::Failed(error) | RungFailure::Asset(error)) => {
                reasons.push(format!("{}: {}", unit.as_str(), rung_reason(&error)));
                last = Some(error);
            }
        }
    }
    Err(walk_ending(model, skipped && (last.is_some() || !tried_absent), reasons, last))
}

fn walk_ending<E>(model: &str, waits: bool, reasons: Vec<String>, last: Option<E>) -> WalkFailure<E> {
    if waits {
        compile_ahead::note_waiting(model, &last.as_ref().map_or_else(|| COMPILING_AHEAD_REASON.into(), |_| reasons.join("; ")));
    }
    if let Some(error) = last {
        return WalkFailure::Failed(error);
    }
    let reasons = reasons.join("; ");
    compile_ahead::note_no_rung(&reasons);
    WalkFailure::NoRung(reasons)
}
