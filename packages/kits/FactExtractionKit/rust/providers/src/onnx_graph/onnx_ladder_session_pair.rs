use super::onnx_ladder_session::{walk_ladder, Refused};
use super::open_onnx_session;
use crate::walk_policy::WalkPolicy;
use model_runtime_kit::{ModelCompiledEntry, ModelComputeUnit, ModelPlacements, RungFailure, RuntimeFailure, WalkFailure};
use model_runtime_kit_providers::{assets_compiled_entry, onnx_compiled_entry_from_default};
use onnx_runtime_lib::OnnxRuntimeError;
use ort::session::Session;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub(crate) fn onnx_ladder_session_pair<G>(
    name: &str,
    preferred: ModelComputeUnit,
    placements: &ModelPlacements,
    models: [&Path; 2],
    check: impl Fn(&Session, &Session) -> Result<G, RungFailure<RuntimeFailure>>,
) -> Result<(Session, Session, G), WalkFailure<RuntimeFailure>> {
    let default = onnx_runtime_lib::default_cache_dir();
    walk_pair(name, preferred, placements, &default, WalkPolicy::process(), models,
        |unit, model| onnx_compiled_entry_from_default(unit, &default, model),
        |unit, cache, model| {
            open_onnx_session(unit, model, cache, &BTreeMap::new(),
                |reason| Refused { error: RuntimeFailure::AssetMismatch, reason }, |_, _, _| Ok(()))
        },
        check)
}

#[allow(clippy::too_many_arguments)]
fn walk_pair<S, G>(
    name: &str,
    preferred: ModelComputeUnit,
    placements: &ModelPlacements,
    default: &Result<PathBuf, OnnxRuntimeError>,
    policy: WalkPolicy,
    models: [&Path; 2],
    entry: impl Fn(ModelComputeUnit, &Path) -> ModelCompiledEntry,
    mut open: impl FnMut(ModelComputeUnit, Result<Option<&Path>, OnnxRuntimeError>, &Path)
        -> Result<S, RungFailure<Refused<RuntimeFailure>>>,
    check: impl Fn(&S, &S) -> Result<G, RungFailure<RuntimeFailure>>,
) -> Result<(S, S, G), WalkFailure<RuntimeFailure>> {
    walk_ladder(name, preferred, placements, default, policy,
        |unit| assets_compiled_entry(&models.map(|model| entry(unit, model))),
        |_: &Path| Ok(BTreeMap::new()),
        |unit, cache, _| {
            let prefill = open(unit, cache.clone(), models[0])?;
            let decode = open(unit, cache, models[1])?;
            let geometry = check(&prefill, &decode).map_err(refused_rung)?;
            Ok((prefill, decode, geometry))
        })
}

fn refused_rung(failure: RungFailure<RuntimeFailure>) -> RungFailure<Refused<RuntimeFailure>> {
    match failure {
        RungFailure::Absent(e) => RungFailure::Absent(Refused::of(e)),
        RungFailure::Refused(e) => RungFailure::Refused(Refused::of(e)),
        RungFailure::Failed(e) => RungFailure::Failed(Refused::of(e)),
        RungFailure::Asset(e) => RungFailure::Asset(Refused::of(e)),
    }
}

#[cfg(test)]
#[path = "onnx_ladder_session_pair_tests.rs"]
mod tests;
