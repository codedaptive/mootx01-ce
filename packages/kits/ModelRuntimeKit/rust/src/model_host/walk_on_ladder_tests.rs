// codechi:test zit
use std::cell::Cell;
use crate::process_policy::GPU_LOAD_BARRED;
use super::*;
use super::walk_test_support::{absent, asset, failed, note_refusal, refused, refused_in_process, walk_rule, NOTES, REFUSED};
use ModelComputeUnit::{Cpu, Gpu, NeuralEngine};

type Script = [Option<RungFailure<String>>; 3];
type Landed = Result<(ModelComputeUnit, ModelComputeUnit, Option<&'static str>), WalkFailure<String>>;

struct Row {
    name: &'static str,
    waits: bool,
    start: ModelComputeUnit,
    refused: bool,
    missing: &'static [ModelComputeUnit],
    absent: &'static [ModelComputeUnit],
    unreadable: &'static [ModelComputeUnit],
    script: Script,
    landed: Landed,
    tried: &'static [ModelComputeUnit],
    notes: usize,
}

fn row(name: &'static str, script: Script, landed: Landed, tried: &'static [ModelComputeUnit]) -> Row {
    Row { name, waits: false, start: NeuralEngine, refused: false, missing: &[], absent: &[], unreadable: &[], script, landed, tried, notes: 0 }
}

#[test]
fn walk_on_ladder_walks_under_its_rule() {
    let rows = [
        row("default: an engine refusal walks on", [refused("plan refused"), None, None],
            Ok((NeuralEngine, Gpu, Some("neural-engine: plan refused"))), &[NeuralEngine, Gpu]),
        row("failed rungs walk to the next", [failed("ne broke"), failed("gpu broke"), None],
            Ok((NeuralEngine, Cpu, Some("neural-engine: ne broke; gpu: gpu broke"))), &[NeuralEngine, Gpu, Cpu]),
        row("a gap is skipped", [absent("no neural-engine provider in this library"), None, None],
            Ok((NeuralEngine, Gpu, Some("neural-engine: no neural-engine provider in this library"))), &[NeuralEngine, Gpu]),
        row("every rung fails: the last error", [failed("ne broke"), failed("gpu broke"), failed("cpu broke")],
            Err(WalkFailure::Failed("cpu broke".into())), &[NeuralEngine, Gpu, Cpu]),
        Row { missing: &[Gpu], ..row("uncaptured missing GPU entry is skipped, failed rung", [absent("no ne"), failed("gpu broke"), failed("cpu broke")],
            Err(WalkFailure::Failed("cpu broke".into())), &[NeuralEngine, Cpu]) },
        Row { missing: &[NeuralEngine], ..row("uncaptured missing engine entry lands on the GPU", [None, None, None],
            Ok((NeuralEngine, Gpu, Some("neural-engine: compiled entry missing; not compiled at use"))), &[Gpu]) },
        Row { unreadable: &[NeuralEngine], ..row("uncaptured unreadable engine entry is tried", [None, None, None],
            Ok((NeuralEngine, NeuralEngine, None)), &[NeuralEngine]) },
        Row { missing: &[NeuralEngine, Gpu, Cpu], ..row("uncaptured every entry missing: no rung", [None, None, None],
            Err(WalkFailure::NoRung("neural-engine: compiled entry missing; not compiled at use; gpu: compiled entry missing; not compiled at use; cpu: compiled entry missing; not compiled at use".into())), &[]) },
        Row { missing: &[NeuralEngine, Gpu], absent: &[Cpu], ..row("uncaptured missing and absent: no rung", [None, None, None],
            Err(WalkFailure::NoRung("neural-engine: compiled entry missing; not compiled at use; gpu: compiled entry missing; not compiled at use; cpu: no cpu backend in this port".into())), &[]) },
        row("every rung absent: no rung", [absent("no ne"), absent("no gpu"), absent("no cpu")],
            Err(WalkFailure::NoRung("neural-engine: no ne; gpu: no gpu; cpu: no cpu".into())), &[NeuralEngine, Gpu, Cpu]),
        Row { absent: &[NeuralEngine, Gpu, Cpu], ..row("every unit absent in this port: no rung", [None, None, None],
            Err(WalkFailure::NoRung("neural-engine: no neural-engine backend in this port; gpu: no gpu backend in this port; cpu: no cpu backend in this port".into())), &[]) },
        Row { absent: &[NeuralEngine], ..row("a unit absent in this port", [None, None, None],
            Ok((NeuralEngine, Gpu, Some("neural-engine: no neural-engine backend in this port"))), &[Gpu]) },
        Row { waits: true, notes: 1, ..row("wait: an engine refusal stops the walk", [refused("plan refused\nplan detail"), None, None],
            Err(WalkFailure::Refused("plan refused".into())), &[NeuralEngine]) },
        Row { waits: true, refused: true, ..row("wait: the GPU is barred after a refusal", [failed("ne broke"), None, None],
            Err(WalkFailure::Refused(GPU_LOAD_BARRED.into())), &[NeuralEngine]) },
        Row { start: Gpu, ..row("a GPU start begins at the GPU", [failed("ne broke"), None, None],
            Ok((Gpu, Gpu, None)), &[Gpu]) },
        Row { waits: true, ..row("wait: a GPU refusal is a failed rung", [failed("ne broke"), refused("gpu refused"), None],
            Ok((NeuralEngine, Cpu, Some("neural-engine: ne broke; gpu: gpu refused"))), &[NeuralEngine, Gpu, Cpu]) },
    ];
    for row in rows {
        REFUSED.with(|cell| cell.set(row.refused));
        NOTES.with(|cell| cell.set(0));
        let placements = ModelPlacements::default();
        let mut tried = Vec::new();
        let rule = walk_rule(row.waits, row.start);
        let walked = walk_on_ladder("m", rule, row.absent, &placements,
            |unit| match unit {
                unit if row.missing.contains(&unit) => ModelCompiledEntry::Missing,
                unit if row.unreadable.contains(&unit) => ModelCompiledEntry::Unreadable,
                _ => ModelCompiledEntry::None,
            }, |unit| {
            tried.push(unit);
            row.script[unit as usize].clone().map_or(Ok(()), Err)
        });
        let landed = walked.map(|(_, placement)| (placement.requested_unit, placement.unit, placement.fallback_reason));
        let expected = row.landed.clone().map(|(requested, unit, reason)| (requested, unit, reason.map(String::from)));
        assert_eq!(landed, expected, "{}: result", row.name);
        assert_eq!(tried, row.tried, "{}: rungs tried", row.name);
        assert_eq!(NOTES.with(Cell::get), row.notes, "{}: refusals noted", row.name);
        let recorded = row.landed.map(|(requested_unit, unit, reason)| ModelPlacement {
            model: "m".into(), requested_unit, unit, fallback_reason: reason.map(String::from) });
        assert_eq!(placements.all(), recorded.into_iter().collect::<Vec<_>>(), "{}: placements recorded", row.name);
    }
}

const ASSET: &str = "bad graph";

#[test]
fn walk_on_ladder_capture_endings() {
    let rows: [(_, &[ModelComputeUnit], bool, &[ModelComputeUnit], Script, Result<(), WalkFailure<String>>, &[ModelComputeUnit], Option<&str>, Option<&str>); 11] = [
        ("failed rung", &[NeuralEngine], false, &[], [None, failed("gpu broke"), absent("no cpu")],
            Err(WalkFailure::Failed("gpu broke".into())), &[NeuralEngine], Some("neural-engine: compiled entry missing; compiling ahead; gpu: gpu broke; cpu: no cpu"), None),
        ("tried rungs absent", &[NeuralEngine], false, &[], [None, absent("no gpu\nprovider detail"), absent("no cpu")],
            Err(WalkFailure::NoRung("neural-engine: compiled entry missing; compiling ahead; gpu: no gpu; cpu: no cpu".into())),
            &[NeuralEngine], None, Some("neural-engine: compiled entry missing; compiling ahead; gpu: no gpu; cpu: no cpu")),
        ("skipped without a try", &[NeuralEngine], false, &[Gpu, Cpu], [None, None, None],
            Err(WalkFailure::NoRung("neural-engine: compiled entry missing; compiling ahead; gpu: no gpu backend in this port; cpu: no cpu backend in this port".into())),
            &[NeuralEngine], Some("compiled entry missing; compiling ahead"), Some("neural-engine: compiled entry missing; compiling ahead; gpu: no gpu backend in this port; cpu: no cpu backend in this port")),
        ("all units absent from port", &[NeuralEngine], false, &[NeuralEngine, Gpu, Cpu], [None, None, None],
            Err(WalkFailure::NoRung("neural-engine: no neural-engine backend in this port; gpu: no gpu backend in this port; cpu: no cpu backend in this port".into())),
            &[], None, Some("neural-engine: no neural-engine backend in this port; gpu: no gpu backend in this port; cpu: no cpu backend in this port")),
        ("landed rung", &[NeuralEngine], false, &[], [None, None, None], Ok(()), &[NeuralEngine], None, None),
        ("gpu skipped, cpu failed", &[Gpu], false, &[], [absent("no ne"), failed("gpu broke"), failed("cpu broke")],
            Err(WalkFailure::Failed("cpu broke".into())), &[Gpu], Some("neural-engine: no ne; gpu: compiled entry missing; compiling ahead; cpu: cpu broke"), None),
        ("refused rung", &[], true, &[], [refused("ne denied"), None, None],
            Err(WalkFailure::Refused("ne denied".into())), &[], None, None),
        ("missing GPU and CPU asset failure in scope: off with the asset failure, GPU still noted", &[Gpu], false, &[],
            [absent("no ne"), failed("gpu broke"), asset(ASSET)], Err(WalkFailure::Failed(ASSET.into())), &[Gpu], None, None),
        ("engine missing, GPU asset failure, CPU missing in scope: off without trying the CPU, both noted", &[NeuralEngine, Cpu], false, &[],
            [None, asset(ASSET), None], Err(WalkFailure::Failed(ASSET.into())), &[NeuralEngine, Cpu], None, None),
        ("asset failure in scope with no missing entry: walks on", &[], false, &[], [asset(ASSET), None, None],
            Ok(()), &[], None, None),
        ("engine asset failure before a missing GPU in scope: walks on to the CPU", &[Gpu], false, &[], [asset(ASSET), None, None],
            Ok(()), &[Gpu], None, None),
    ];
    let unreadable = (
        ("unreadable engine is attempted", &[][..], false, &[][..],
            [absent("model cache directory could not be created at /x: denied"), None, None],
            Ok(()), &[][..], None, None),
        &[NeuralEngine][..], Some((Gpu, "neural-engine: model cache directory could not be created at /x: denied")),
    );
    let mut failures = 0;
    for ((name, missing_units, waits, port_absent, script, expected, missing, waiting, no_rung), unreadable_units, placement) in
        rows.into_iter().map(|row| (row, &[][..], None)).chain([unreadable]) {
        let checked = std::panic::catch_unwind(|| {
            let placements = ModelPlacements::default();
            let mut tried = Vec::new();
            let rule = walk_rule(waits, NeuralEngine);
            let (walked, captured) = crate::compile_ahead::capturing(|| {
                walk_on_ladder("m", rule, port_absent, &placements,
                    |unit| if missing_units.contains(&unit) { ModelCompiledEntry::Missing }
                        else if unreadable_units.contains(&unit) { ModelCompiledEntry::Unreadable }
                        else { ModelCompiledEntry::None },
                    |unit| { tried.push(unit); script[unit as usize].clone().map_or(Ok(()), Err) })
            });
            if let Some((unit, reason)) = placement {
                let placed = &walked.as_ref().unwrap().1;
                assert_eq!((placed.unit, placed.fallback_reason.as_deref()), (unit, Some(reason)), "{name}: placement");
                assert_eq!(tried, [NeuralEngine, Gpu], "{name}: attempts");
            }
            assert_eq!(captured.waiting.as_ref().map(|w| w.model.as_str()), waiting.map(|_| "m"), "{name}: model");
            assert_eq!(
                (walked.map(|_| ()), captured.missing.as_slice(), captured.waiting.as_ref().map(|w| w.reason.as_str()), captured.no_rung.as_deref()),
                (expected, missing, waiting, no_rung), "{name}",
            );
        });
        failures += usize::from(checked.is_err());
    }
    assert_eq!(failures, 0, "capture ending rows failed");
}

#[test]
fn walk_under_rule_walks_under_the_rule_it_is_given() {
    use crate::process_policy::EngineRefusalRule::{FallBack, Wait};
    let _guard = crate::process_policy::GPU_FIRST_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());

    let rows = [
        (Wait, Row { notes: 1, ..row("wait: engine refuses", [refused("plan refused"), None, None],
            Err(WalkFailure::Refused("plan refused".into())), &[NeuralEngine]) }),
        (FallBack, row("fallback: engine refuses", [refused("plan refused"), None, None],
            Ok((NeuralEngine, Gpu, Some("neural-engine: plan refused"))), &[NeuralEngine, Gpu])),
        (Wait, Row { refused: true, ..row("wait: GPU barred", [failed("ne broke"), None, None],
            Err(WalkFailure::Refused(GPU_LOAD_BARRED.into())), &[NeuralEngine]) }),
    ];
    for (rule, row) in rows {
        REFUSED.with(|cell| cell.set(row.refused));
        NOTES.with(|cell| cell.set(0));
        let placements = ModelPlacements::default();
        let mut tried = Vec::new();
        let walked = walk_under_rule("m", None, NeuralEngine, &[], &placements, rule,
            refused_in_process, note_refusal, |_| ModelCompiledEntry::None, |unit| {
                tried.push(unit);
                row.script[unit as usize].clone().map_or(Ok(()), Err)
            });
        let landed = walked.map(|(_, placement)| (placement.requested_unit, placement.unit, placement.fallback_reason));
        let expected = row.landed.map(|(requested, unit, reason)| (requested, unit, reason.map(String::from)));
        assert_eq!(landed, expected, "{}: result", row.name);
        assert_eq!(tried, row.tried, "{}: rungs tried", row.name);
        assert_eq!(NOTES.with(Cell::get), row.notes, "{}: refusals noted", row.name);
    }
}

#[test]
fn walk_under_rule_reads_the_process_rules() {
    use crate::process_policy::{self, EngineRefusalRule};
    struct RestoreRules;
    impl Drop for RestoreRules {
        fn drop(&mut self) {
            process_policy::set_engine_refusal_rule(EngineRefusalRule::FallBack);
            process_policy::set_gpu_first_models(Default::default());
        }
    }
    let _guard = process_policy::GPU_FIRST_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let _restore = RestoreRules;
    process_policy::set_engine_refusal_rule(EngineRefusalRule::Wait);
    process_policy::set_gpu_first_models(["pinned-walk-pkg".to_string()].into());

    let rows = [
        ("pinned-walk-pkg", row("gpu-first by package id", [refused("plan refused"), None, None],
            Ok((Gpu, Gpu, None)), &[Gpu])),
        ("pinned-walk-other-pkg", Row { notes: 1, ..row("process rule wait: engine refuses", [refused("plan refused"), None, None],
            Err(WalkFailure::Refused("plan refused".into())), &[NeuralEngine]) }),
    ];
    for (package_id, row) in rows {
        REFUSED.with(|cell| cell.set(false));
        NOTES.with(|cell| cell.set(0));
        let mut tried = Vec::new();
        let walked = walk_under_rule("m", Some(package_id), NeuralEngine, &[], &ModelPlacements::default(),
            process_policy::engine_refusal_rule(), refused_in_process, note_refusal, |_| ModelCompiledEntry::None, |unit| {
                tried.push(unit);
                row.script[unit as usize].clone().map_or(Ok(()), Err)
            });
        let landed = walked.map(|(_, placement)| (placement.requested_unit, placement.unit, placement.fallback_reason));
        let expected = row.landed.map(|(requested, unit, reason)| (requested, unit, reason.map(String::from)));
        assert_eq!(landed, expected, "{}: result", row.name);
        assert_eq!(tried, row.tried, "{}: rungs tried", row.name);
        assert_eq!(NOTES.with(Cell::get), row.notes, "{}: refusals noted", row.name);
    }
}
