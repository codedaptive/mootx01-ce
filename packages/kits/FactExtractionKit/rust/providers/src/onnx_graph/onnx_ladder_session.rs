use super::{open_onnx_session, OnnxSignature};
use crate::walk_policy::WalkPolicy;
use model_runtime_kit::{walk_under_rule, ModelCompiledEntry, ModelComputeUnit, ModelPlacements, RungFailure, WalkFailure};
use model_runtime_kit_providers::{onnx_compiled_entry_from_default, unit_cache_dir_from_default};
use onnx_runtime_lib::OnnxRuntimeError;
use ort::session::Session;
use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

pub(crate) fn onnx_ladder_session<E: fmt::Display>(
    name: &str,
    preferred: ModelComputeUnit,
    model: &Path,
    vitisai_options: impl Fn(&Path) -> Result<BTreeMap<String, String>, E>,
    error: impl Fn(String) -> E,
    check: impl Fn(&Session, &OnnxSignature<'_>, &OnnxSignature<'_>) -> Result<(), E>,
) -> Result<Session, WalkFailure<E>> {
    let default = onnx_runtime_lib::default_cache_dir();
    walk_ladder(name, preferred, ModelPlacements::shared(), &default, WalkPolicy::process(),
        |unit| onnx_compiled_entry_from_default(unit, &default, model),
        vitisai_options,
        |unit, cache, options| {
            open_onnx_session(unit, model, cache, options, |reason| Refused { error: error(reason.clone()), reason },
                |session, inputs, outputs| check(session, inputs, outputs).map_err(Refused::of))
        })
}

pub(super) struct Refused<E> {
    pub(super) reason: String,
    pub(super) error: E,
}

impl<E: fmt::Display> Refused<E> {
    pub(super) fn of(error: E) -> Self {
        Refused { reason: error.to_string(), error }
    }
}

impl<E> fmt::Display for Refused<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.reason)
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn walk_ladder<T, E: fmt::Display>(
    name: &str,
    preferred: ModelComputeUnit,
    placements: &ModelPlacements,
    default: &Result<PathBuf, OnnxRuntimeError>,
    policy: WalkPolicy,
    entry: impl Fn(ModelComputeUnit) -> ModelCompiledEntry,
    vitisai_options: impl Fn(&Path) -> Result<BTreeMap<String, String>, E>,
    mut open: impl FnMut(ModelComputeUnit, Result<Option<&Path>, OnnxRuntimeError>, &BTreeMap<String, String>)
        -> Result<T, RungFailure<Refused<E>>>,
) -> Result<T, WalkFailure<E>> {
    let walked = walk_under_rule(name, None, preferred, &[], placements,
        policy.rule, policy.refused_in_process, policy.note_refusal,
        entry,
        |unit| {
            let cache = unit_cache_dir_from_default(unit, default);
            let options = match (unit, &cache) {
                (ModelComputeUnit::NeuralEngine, Ok(Some(dir))) => {
                    vitisai_options(dir).map_err(|e| RungFailure::Failed(Refused::of(e)))?
                }
                _ => BTreeMap::new(),
            };
            open(unit, cache, &options)
        });
    match walked {
        Ok((session, _)) => Ok(session),
        Err(WalkFailure::Failed(carrier)) => Err(WalkFailure::Failed(carrier.error)),
        Err(WalkFailure::Refused(reason)) => Err(WalkFailure::Refused(reason)),
        Err(WalkFailure::NoRung(reasons)) => Err(WalkFailure::NoRung(reasons)),
    }
}

#[cfg(test)]
#[path = "onnx_ladder_session_tests.rs"]
mod tests;
