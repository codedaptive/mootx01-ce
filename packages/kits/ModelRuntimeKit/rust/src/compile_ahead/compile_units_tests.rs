// codechi:test zit
use std::sync::Mutex;
use crate::process_policy::EngineRefusalRule;
use crate::{host_error_for_walk, walk_under_rule, ModelCompiledEntry, ModelComputeUnit, ModelHostError, ModelPlacements, RungFailure};
use ModelComputeUnit::Gpu;
use super::compile_units::compile_units;
use super::{CompileOutcome, ModelUnitCompile};

#[test]
fn compile_units_bars_the_gpu_when_a_refusal_is_recorded_in_the_process() {
    let rows: [(&str, &[ModelComputeUnit], fn() -> bool, Vec<ModelUnitCompile>, &[ModelComputeUnit]); 1] = [
        ("refusal recorded in the process: gpu barred, never attempted", &[Gpu], || true,
         vec![ModelUnitCompile { model: "m".into(), unit: Gpu, outcome: CompileOutcome::BarredByEngineRefusal }], &[]),
    ];
    for (name, units, refused_in_process, outcomes, attempted) in rows {
        let tried = Mutex::new(Vec::new());
        let compiled = compile_units("m", units, refused_in_process, |_, _| {}, |_| {
            walk_under_rule("m", None, ModelComputeUnit::NeuralEngine, &[], &ModelPlacements::default(),
                EngineRefusalRule::FallBack, || false, || {}, |_| ModelCompiledEntry::Missing,
                |unit| { tried.lock().unwrap().push(unit); Ok::<_, RungFailure<ModelHostError>>(()) })
                .map(drop).map_err(|failure| host_error_for_walk(failure, |reason| ModelHostError::EngineRefused { model: "m".into(), reason }))
        });
        assert_eq!(compiled, outcomes, "{name}: outcomes");
        assert_eq!(tried.into_inner().unwrap(), attempted, "{name}: units attempted");
    }
}
