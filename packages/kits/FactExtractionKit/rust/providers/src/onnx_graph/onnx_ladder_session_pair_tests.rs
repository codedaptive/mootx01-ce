// codechi:test zut
use super::super::test_support::{default_dir, expected, received, Cache, DEFAULT, DIR, NOT_CREATED, NO_DIR};
use super::*;
use model_runtime_kit::compile_ahead::capturing_missing;
use model_runtime_kit::process_policy::EngineRefusalRule::{self, *};
use ModelCompiledEntry::{InPlace, Missing};
use ModelComputeUnit::*;
use RuntimeFailure::*;

type Call = (ModelComputeUnit, &'static str, Cache);

const PREFILL: &str = "prefill_b.onnx";
const DECODE: &str = "decode_b.onnx";

#[derive(Clone, Copy)]
enum Open { Opens, Fails, Refuses, Absent }

struct Row {
    name: &'static str,
    default: Result<&'static str, ()>,
    preferred: ModelComputeUnit,
    rule: EngineRefusalRule,
    open: fn(ModelComputeUnit, &str) -> Open,
    check: fn(ModelComputeUnit) -> Result<&'static str, RungFailure<RuntimeFailure>>,
    entry: fn(ModelComputeUnit, &str) -> ModelCompiledEntry,
    missing: Vec<ModelComputeUnit>,
    calls: Vec<Call>,
    expected: Result<(ModelComputeUnit, Option<&'static str>), WalkFailure<RuntimeFailure>>,
}

fn row(name: &'static str, preferred: ModelComputeUnit, open: fn(ModelComputeUnit, &str) -> Open, calls: Vec<Call>,
    expected: Result<(ModelComputeUnit, Option<&'static str>), WalkFailure<RuntimeFailure>>) -> Row {
    Row { name, default: Ok(DEFAULT), preferred, rule: FallBack, open, check: |_| Ok("geometry"),
        entry: |_, _| InPlace, missing: vec![], calls, expected }
}

#[test]
fn walk_pair_opens_both_graphs_on_one_rung() {
    let rows = [
        row("both graphs open on the gpu", Gpu, |_, _| Open::Opens, vec![(Gpu, PREFILL, DIR), (Gpu, DECODE, DIR)], Ok((Gpu, None))),
        row("decode fails on the npu: both open again on the gpu", NeuralEngine,
            |unit, model| if unit == NeuralEngine && model == DECODE { Open::Fails } else { Open::Opens },
            vec![(NeuralEngine, PREFILL, DIR), (NeuralEngine, DECODE, DIR), (Gpu, PREFILL, DIR), (Gpu, DECODE, DIR)],
            Ok((Gpu, Some("neural-engine: decode_b.onnx on neural-engine")))),
        row("prefill fails on the npu: decode is not opened there", NeuralEngine,
            |unit, model| if unit == NeuralEngine && model == PREFILL { Open::Fails } else { Open::Opens },
            vec![(NeuralEngine, PREFILL, DIR), (Gpu, PREFILL, DIR), (Gpu, DECODE, DIR)],
            Ok((Gpu, Some("neural-engine: prefill_b.onnx on neural-engine")))),
        Row { check: |unit| if unit == Gpu { Err(RungFailure::Asset(AssetMismatch)) } else { Ok("geometry") },
            ..row("the check fails on the gpu: the pair opens on the cpu", Gpu, |_, _| Open::Opens,
                vec![(Gpu, PREFILL, DIR), (Gpu, DECODE, DIR), (Cpu, PREFILL, NO_DIR), (Cpu, DECODE, NO_DIR)],
                Ok((Cpu, Some("gpu: assetMismatch")))) },
        Row { check: |unit| if unit == Gpu { Err(RungFailure::Asset(AssetMismatch)) } else { Ok("geometry") },
            entry: |unit, _| if unit == NeuralEngine { Missing } else { InPlace }, missing: vec![NeuralEngine],
            ..row("captured, the npu skipped, the check fails on the gpu: an asset failure, the cpu is not tried", NeuralEngine,
                |_, _| Open::Opens, vec![(Gpu, PREFILL, DIR), (Gpu, DECODE, DIR)],
                Err(WalkFailure::Failed(AssetMismatch))) },
        Row { check: |unit| if unit == Gpu { Err(RungFailure::Failed(AssetMismatch)) } else { Ok("geometry") },
            entry: |unit, _| if unit == NeuralEngine { Missing } else { InPlace }, missing: vec![NeuralEngine],
            ..row("captured, the npu skipped, the check fails (not asset) on the gpu: the pair opens on the cpu", NeuralEngine,
                |_, _| Open::Opens,
                vec![(Gpu, PREFILL, DIR), (Gpu, DECODE, DIR), (Cpu, PREFILL, NO_DIR), (Cpu, DECODE, NO_DIR)],
                Ok((Cpu, Some("neural-engine: compiled entry missing; compiling ahead; gpu: assetMismatch")))) },
        Row { check: |unit| if unit == Gpu { Err(RungFailure::Failed(AssetMismatch)) } else { Ok("geometry") },
            entry: |unit, _| if unit == NeuralEngine { Missing } else { InPlace }, missing: vec![NeuralEngine],
            ..row("captured, the npu skipped, the check fails (not asset) on the gpu: the cpu is absent, the walk ends on the gpu's failure", NeuralEngine,
                |unit, _| if unit == Cpu { Open::Absent } else { Open::Opens },
                vec![(Gpu, PREFILL, DIR), (Gpu, DECODE, DIR), (Cpu, PREFILL, NO_DIR)],
                Err(WalkFailure::Failed(AssetMismatch))) },
        Row { check: |_| Err(RungFailure::Asset(UnsupportedPackage)),
            ..row("every rung fails: the last rung's error", Gpu,
                |unit, model| if unit == Gpu && model == DECODE { Open::Fails } else { Open::Opens },
                vec![(Gpu, PREFILL, DIR), (Gpu, DECODE, DIR), (Cpu, PREFILL, NO_DIR), (Cpu, DECODE, NO_DIR)],
                Err(WalkFailure::Failed(UnsupportedPackage))) },
        Row { rule: Wait, ..row("wait stops at a decode refusal on the npu", NeuralEngine,
            |unit, model| if unit == NeuralEngine && model == DECODE { Open::Refuses } else { Open::Opens },
            vec![(NeuralEngine, PREFILL, DIR), (NeuralEngine, DECODE, DIR)],
            Err(WalkFailure::Refused("decode_b.onnx on neural-engine".into()))) },
        row("every rung is absent: no rung", NeuralEngine, |_, _| Open::Absent,
            vec![(NeuralEngine, PREFILL, DIR), (Gpu, PREFILL, DIR), (Cpu, PREFILL, NO_DIR)],
            Err(WalkFailure::NoRung(
                "neural-engine: prefill_b.onnx on neural-engine; gpu: prefill_b.onnx on gpu; cpu: prefill_b.onnx on cpu".into()))),
        Row { default: Err(()), ..row("failed default: npu and gpu get the cause, the pair opens on the cpu", NeuralEngine,
            |_, _| Open::Opens,
            vec![(NeuralEngine, PREFILL, Err(NOT_CREATED)), (Gpu, PREFILL, Err(NOT_CREATED)), (Cpu, PREFILL, NO_DIR), (Cpu, DECODE, NO_DIR)],
            Ok((Cpu, Some("neural-engine: model cache directory could not be created at /nonexistent/onnx-cache: denied; \
gpu: model cache directory could not be created at /nonexistent/onnx-cache: denied")))) },
        Row { entry: |unit, model| if unit == NeuralEngine && model == DECODE { Missing } else { InPlace },
            missing: vec![NeuralEngine], ..row("decode missing on the npu: the npu rung is skipped, both open on the gpu", NeuralEngine,
            |_, _| Open::Opens, vec![(Gpu, PREFILL, DIR), (Gpu, DECODE, DIR)],
            Ok((Gpu, Some("neural-engine: compiled entry missing; compiling ahead")))) },
    ];
    for row in rows {
        let placements = ModelPlacements::default();
        let mut calls = Vec::new();
        let name = |model: &Path| if model == Path::new(PREFILL) { PREFILL } else { DECODE };
        let (result, missing) = capturing_missing(|| walk_pair("pair model", row.preferred, &placements, &default_dir(row.default),
            WalkPolicy { rule: row.rule, refused_in_process: || false, note_refusal: || {} },
            [Path::new(PREFILL), Path::new(DECODE)],
            |unit, model| (row.entry)(unit, name(model)),
            |unit, cache, model| {
                let model = name(model);
                calls.push((unit, model, received(&cache)));
                if let Err(cause) = cache {
                    return Err(RungFailure::Absent(Refused { reason: cause.to_string(), error: AssetMismatch }));
                }
                let refusal = || Refused { reason: format!("{model} on {}", unit.as_str()), error: AssetMismatch };
                match (row.open)(unit, model) {
                    Open::Opens => Ok((unit, model)),
                    Open::Fails => Err(RungFailure::Failed(refusal())),
                    Open::Refuses => Err(RungFailure::Refused(refusal())),
                    Open::Absent => Err(RungFailure::Absent(refusal())),
                }
            },
            |prefill: &(ModelComputeUnit, &str), decode: &(ModelComputeUnit, &str)| {
                assert_eq!(prefill.0, decode.0, "{}: one rung", row.name);
                (row.check)(prefill.0)
            }));
        let form = |list: &[Call]| list.iter().map(|(unit, model, cache)| (*unit, *model, expected(*cache))).collect::<Vec<_>>();
        assert_eq!(missing, row.missing, "{}", row.name);
        assert_eq!(calls, form(&row.calls), "{}", row.name);
        match row.expected {
            Ok((unit, fallback)) => {
                assert_eq!(result, Ok(((unit, PREFILL), (unit, DECODE), "geometry")), "{}", row.name);
                let placement = placements.all().pop().unwrap_or_else(|| panic!("{}: nothing recorded", row.name));
                assert_eq!((placement.model.as_str(), placement.unit, placement.fallback_reason.as_deref()),
                    ("pair model", unit, fallback), "{}", row.name);
            }
            Err(failure) => {
                assert_eq!(result.err(), Some(failure), "{}", row.name);
                assert!(placements.all().is_empty(), "{}", row.name);
            }
        }
    }
}
