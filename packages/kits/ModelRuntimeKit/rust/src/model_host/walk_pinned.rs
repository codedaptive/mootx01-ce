use std::fmt;
use crate::compile_ahead::{self, CompileOutcome};
use crate::process_policy::{gpu_barred, note_if_waiting, EngineRefusalRule, GPU_LOAD_BARRED};
use super::{rung_reason, ModelCompiledEntry, ModelComputeUnit, ModelPlacement, ModelPlacements, RungFailure, WalkFailure, WalkRule};

enum Stop<E> { Barred, Rung(RungFailure<E>) }

pub(super) fn walk_pinned<T, E: fmt::Display>(
    model: &str,
    rule: &WalkRule,
    absent: &[ModelComputeUnit],
    placements: &ModelPlacements,
    pin: ModelComputeUnit,
    entry: impl Fn(ModelComputeUnit) -> ModelCompiledEntry,
    mut attempt: impl FnMut(ModelComputeUnit) -> Result<T, RungFailure<E>>,
) -> Result<(T, ModelPlacement), WalkFailure<E>> {
    let on_ladder = rule.start.fallback_order().contains(&pin) && !absent.contains(&pin);
    let barred = || compile_ahead::pin_barred() || gpu_barred(rule.refusal, pin, (rule.refused_in_process)());
    if on_ladder && barred() {
        return Err(WalkFailure::Refused(GPU_LOAD_BARRED.into()));
    }
    let ends_on_refusal = pin == ModelComputeUnit::NeuralEngine && rule.refusal == EngineRefusalRule::Wait;
    let loaded = match on_ladder.then(|| entry(pin)).unwrap_or(ModelCompiledEntry::None) {
        ModelCompiledEntry::None => {
            compile_ahead::record_outcome(CompileOutcome::NothingToCompile);
            let reasons = format!("{}: nothing to compile", pin.as_str());
            compile_ahead::note_no_rung(&reasons);
            return Err(WalkFailure::NoRung(reasons));
        }
        ModelCompiledEntry::Missing | ModelCompiledEntry::Unreadable => compiling(model, pin, &barred, &mut attempt),
        ModelCompiledEntry::InPlace => match guarded(pin, &barred, &mut attempt) {
            Ok(value) => {
                compile_ahead::record_outcome(CompileOutcome::AlreadyCompiled);
                Ok(value)
            }
            Err(Stop::Rung(RungFailure::Refused(error))) if ends_on_refusal => Err(Stop::Rung(RungFailure::Refused(error))),
            Err(Stop::Rung(RungFailure::Refused(_) | RungFailure::Failed(_) | RungFailure::Asset(_))) if matches!(entry(pin), ModelCompiledEntry::Missing | ModelCompiledEntry::Unreadable) =>
                compiling(model, pin, &barred, &mut attempt),
            Err(stop) => Err(stop),
        },
    };
    let value = loaded.map_err(|stop| pinned_ending(stop, pin, rule))?;
    let placement = ModelPlacement {
        model: model.to_string(), requested_unit: rule.start, unit: pin,
        fallback_reason: (pin != rule.start).then(|| format!("{}: pinned compile of {}", rule.start.as_str(), pin.as_str())),
    };
    placements.record(placement.clone());
    Ok((value, placement))
}

fn pinned_ending<E: fmt::Display>(stop: Stop<E>, pin: ModelComputeUnit, rule: &WalkRule) -> WalkFailure<E> {
    match stop {
        Stop::Barred => WalkFailure::Refused(GPU_LOAD_BARRED.into()),
        Stop::Rung(RungFailure::Refused(error)) if pin == ModelComputeUnit::NeuralEngine && note_if_waiting(rule.refusal, rule.note_refusal) =>
            WalkFailure::Refused(rung_reason(&error)),
        Stop::Rung(RungFailure::Absent(error)) => {
            let reasons = format!("{}: {}", pin.as_str(), rung_reason(&error));
            compile_ahead::note_no_rung(&reasons);
            WalkFailure::NoRung(reasons)
        }
        Stop::Rung(RungFailure::Refused(error) | RungFailure::Failed(error) | RungFailure::Asset(error)) => WalkFailure::Failed(error),
    }
}

fn guarded<T, E>(
    unit: ModelComputeUnit,
    barred: &impl Fn() -> bool,
    attempt: &mut impl FnMut(ModelComputeUnit) -> Result<T, RungFailure<E>>,
) -> Result<T, Stop<E>> {
    if barred() {
        return Err(Stop::Barred);
    }
    attempt(unit).map_err(Stop::Rung)
}

fn compiling<T, E>(
    model: &str,
    unit: ModelComputeUnit,
    barred: &impl Fn() -> bool,
    attempt: &mut impl FnMut(ModelComputeUnit) -> Result<T, RungFailure<E>>,
) -> Result<T, Stop<E>> {
    if barred() {
        return Err(Stop::Barred);
    }
    compile_ahead::announce(model, unit);
    let value = attempt(unit).map_err(Stop::Rung)?;
    compile_ahead::record_outcome(CompileOutcome::Compiled);
    Ok(value)
}
