// codechi:test rit
use super::super::test_support::{default_dir, expected, received, Cache, DEFAULT, DIR, NOT_CREATED, NO_DIR};
use super::*;
use model_runtime_kit::compile_ahead::capturing_missing;
use model_runtime_kit::process_policy::{self, EngineRefusalRule};
use EngineRefusalRule::*;
use ModelComputeUnit::*;

type Options = Vec<(&'static str, &'static str)>;

struct Row {
    name: &'static str,
    default: Result<&'static str, ()>, preferred: ModelComputeUnit, rule: EngineRefusalRule, refused_in_process: fn() -> bool, refusing: Option<ModelComputeUnit>,
    opens_on: Option<ModelComputeUnit>, absent: bool,
    vitisai: Result<&'static str, &'static str>,
    entry: fn(ModelComputeUnit) -> ModelCompiledEntry,
    missing: Vec<ModelComputeUnit>,
    calls: Vec<(ModelComputeUnit, Cache, Options)>,
    expected: Result<(ModelComputeUnit, Option<&'static str>), WalkFailure<String>>,
}

fn row(name: &'static str, opens_on: Option<ModelComputeUnit>, calls: Vec<(ModelComputeUnit, Cache, Options)>,
    expected: Result<(ModelComputeUnit, Option<&'static str>), WalkFailure<String>>) -> Row {
    Row { name, default: Ok(DEFAULT), preferred: NeuralEngine, rule: FallBack, refused_in_process: || false, refusing: None,
        opens_on, absent: false, vitisai: Ok("vaip.json"),
        entry: |_| ModelCompiledEntry::InPlace, missing: vec![], calls, expected }
}

#[test]
fn walk_ladder_opens_on_the_first_unit_that_takes_the_model() {
    let vaip = vec![("config_file", "vaip.json"), ("cache_dir", DEFAULT)];
    let rows = [
        row("npu and gpu refused, cpu opens", Some(Cpu), vec![(NeuralEngine, DIR, vaip.clone()), (Gpu, DIR, vec![]), (Cpu, NO_DIR, vec![])],
            Ok((Cpu, Some("neural-engine: neural-engine reason; gpu: gpu reason")))),
        Row { preferred: Gpu, ..row("gpu preferred opens on gpu", Some(Gpu), vec![(Gpu, DIR, vec![])], Ok((Gpu, None))) },
        row("vitisai options reach the neural-engine rung", Some(NeuralEngine), vec![(NeuralEngine, DIR, vaip.clone())],
            Ok((NeuralEngine, None))),
        Row { vitisai: Err("no vitisai config"), ..row("vitisai options error fails the neural-engine rung", Some(Gpu),
            vec![(Gpu, DIR, vec![])], Ok((Gpu, Some("neural-engine: no vitisai config")))) },
        row("every rung refused", None, vec![(NeuralEngine, DIR, vaip.clone()), (Gpu, DIR, vec![]), (Cpu, NO_DIR, vec![])],
            Err(WalkFailure::Failed("cpu error".into()))),
        Row { rule: Wait, refusing: Some(NeuralEngine), ..row("wait stops at an npu refusal", Some(Gpu),
            vec![(NeuralEngine, DIR, vaip.clone())], Err(WalkFailure::Refused("neural-engine reason".into()))) },
        Row { refusing: Some(NeuralEngine), ..row("fall back walks past an npu refusal to the gpu", Some(Gpu),
            vec![(NeuralEngine, DIR, vaip.clone()), (Gpu, DIR, vec![])], Ok((Gpu, Some("neural-engine: neural-engine reason")))) },
        Row { rule: Wait, refused_in_process: || true, ..row("wait bars the gpu after an engine refusal in the process", Some(Gpu),
            vec![(NeuralEngine, DIR, vaip.clone())],
            Err(WalkFailure::Refused("the Neural Engine refused a model earlier in this process, which loads nothing on the GPU after that; a fresh process runs it".into()))) },
        Row { absent: true, ..row("every rung absent gives no rung with the walk's reasons", None,
            vec![(NeuralEngine, DIR, vaip.clone()), (Gpu, DIR, vec![]), (Cpu, NO_DIR, vec![])],
            Err(WalkFailure::NoRung("neural-engine: neural-engine reason; gpu: gpu reason; cpu: cpu reason".into()))) },
        Row { default: Err(()), ..row("failed default: npu and gpu get the cause without vitisai options, cpu opens", Some(Cpu),
            vec![(NeuralEngine, Err(NOT_CREATED), vec![]), (Gpu, Err(NOT_CREATED), vec![]), (Cpu, NO_DIR, vec![])],
            Ok((Cpu, Some("neural-engine: model cache directory could not be created at /nonexistent/onnx-cache: denied; \
gpu: model cache directory could not be created at /nonexistent/onnx-cache: denied")))) },
        Row { entry: |unit| if unit == NeuralEngine { ModelCompiledEntry::Missing } else { ModelCompiledEntry::InPlace },
            missing: vec![NeuralEngine], ..row("a missing npu entry skips the npu rung and opens on the gpu", Some(Gpu),
            vec![(Gpu, DIR, vec![])], Ok((Gpu, Some("neural-engine: compiled entry missing; compiling ahead")))) },
    ];
    for row in rows {
        let placements = ModelPlacements::default();
        let mut calls = Vec::new();
        let (result, missing) = capturing_missing(|| walk_ladder("ladder model", row.preferred, &placements, &default_dir(row.default),
            WalkPolicy { rule: row.rule, refused_in_process: row.refused_in_process, note_refusal: || {} },
            row.entry,
            |cache: &Path| {
                row.vitisai.map(|config| BTreeMap::from([
                    ("config_file".to_string(), config.to_string()), ("cache_dir".to_string(), cache.display().to_string())]))
                .map_err(str::to_string)
            },
            |unit, cache, options| {
                calls.push((unit, received(&cache), options.clone()));
                let reason = match &cache {
                    Err(cause) => return Err(RungFailure::Absent(Refused { reason: cause.to_string(), error: cause.to_string() })),
                    Ok(_) => format!("{} reason", unit.as_str()),
                };
                if row.opens_on == Some(unit) {
                    return Ok(unit);
                }
                let refusal = Refused { reason, error: format!("{} error", unit.as_str()) };
                Err(match (row.absent, row.refusing == Some(unit)) {
                    (true, _) => RungFailure::Absent(refusal),
                    (false, true) => RungFailure::Refused(refusal),
                    (false, false) => RungFailure::Failed(refusal),
                })
            },
        ));
        assert_eq!(missing, row.missing, "{}", row.name);
        let expected_calls: Vec<_> = row.calls.iter()
            .map(|(unit, cache, options)| (*unit, expected(*cache),
                options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<BTreeMap<_, _>>()))
            .collect();
        assert_eq!(calls, expected_calls, "{}", row.name);
        match row.expected {
            Ok((unit, fallback)) => {
                assert_eq!(result, Ok(unit), "{}", row.name);
                let placement = placements.all().pop().unwrap_or_else(|| panic!("{}: nothing recorded", row.name));
                assert_eq!((placement.model.as_str(), placement.unit, placement.requested_unit, placement.fallback_reason.as_deref()),
                    ("ladder model", unit, row.preferred, fallback), "{}", row.name);
            }
            Err(error) => {
                assert_eq!(result, Err(error), "{}", row.name);
                assert!(placements.all().is_empty(), "{}", row.name);
            }
        }
    }
}

#[test]
fn walk_ladder_starts_a_gpu_first_model_on_the_gpu() {
    let saved = process_policy::gpu_first_models();
    process_policy::set_gpu_first_models(saved.iter().cloned().chain(["gpu-first ladder model".to_string()]).collect());
    let placements = ModelPlacements::default();
    let mut calls = Vec::new();
    let (result, missing) = capturing_missing(|| walk_ladder("gpu-first ladder model", NeuralEngine, &placements, &default_dir(Ok(DEFAULT)),
        WalkPolicy { rule: FallBack, refused_in_process: || false, note_refusal: || {} },
        |_| ModelCompiledEntry::InPlace,
        |_| Ok::<_, String>(BTreeMap::new()),
        |unit, cache, options| {
            calls.push((unit, received(&cache), options.clone()));
            Ok(unit)
        }));
    process_policy::set_gpu_first_models(saved);
    let requested = placements.all().pop().map(|placement| placement.requested_unit);
    assert_eq!(missing, vec![]);
    assert_eq!(calls, vec![(Gpu, expected(DIR), BTreeMap::new())]);
    assert_eq!(result, Ok(Gpu));
    assert_eq!(requested, Some(Gpu));
}
