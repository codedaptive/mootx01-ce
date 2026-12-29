// codechi:test zit
use std::cell::Cell;
use crate::compile_ahead::CompileOutcome;
use crate::process_policy::GPU_LOAD_BARRED;
use super::*;
use super::walk_test_support::{absent, asset, failed, refused, walk_rule, NOTES, REFUSED};
use ModelComputeUnit::{Gpu, NeuralEngine};

type Pinned = Result<Option<&'static str>, WalkFailure<String>>;

struct PinRow {
    name: &'static str,
    pin: ModelComputeUnit,
    waits: bool,
    barred: bool,
    refused: bool,
    entries: [ModelCompiledEntry; 2],
    script: [Option<RungFailure<String>>; 2],
    flips: bool,
    walked: Pinned,
    tried: &'static [ModelComputeUnit],
    announced: &'static [ModelComputeUnit],
    notes: usize,
    outcome: Option<CompileOutcome>,
    no_rung: Option<&'static str>,
}

fn pin_row(name: &'static str, pin: ModelComputeUnit, script: [Option<RungFailure<String>>; 2],
    walked: Pinned, tried: &'static [ModelComputeUnit]) -> PinRow {
    PinRow { name, pin, waits: true, barred: false, refused: false, entries: [ModelCompiledEntry::Missing; 2], script,
        flips: false, walked, tried, announced: &[], notes: 0, outcome: None, no_rung: None }
}

#[test]
fn walk_pinned_ends_under_its_rule() {
    use std::{cell::RefCell, rc::Rc};
    use ModelCompiledEntry::{InPlace, Missing, Unreadable};
    let barred = || Err(WalkFailure::Refused(GPU_LOAD_BARRED.into()));
    let rows = [
        PinRow { refused: true, ..pin_row("wait: the live bar stops a pinned GPU", Gpu, [None, None], barred(), &[]) },
        PinRow { entries: [InPlace, Missing], flips: true, ..pin_row("wait: a bar set by the first attempt stops the retry", Gpu,
            [failed("gpu broke"), None], barred(), &[Gpu]) },
        PinRow { refused: true, waits: false, announced: &[Gpu], outcome: Some(CompileOutcome::Compiled),
            ..pin_row("fallback: no live bar on the GPU", Gpu, [None, None], Ok(Some("neural-engine: pinned compile of gpu")), &[Gpu]) },
        PinRow { entries: [InPlace, Missing], notes: 1, ..pin_row("wait: an engine refusal ends without a retry", NeuralEngine,
            [refused("plan refused"), None], Err(WalkFailure::Refused("plan refused".into())), &[NeuralEngine]) },
        PinRow { entries: [InPlace, Missing], waits: false, announced: &[NeuralEngine], outcome: Some(CompileOutcome::Compiled),
            ..pin_row("fallback: an engine refusal retries through compiling", NeuralEngine, [refused("plan refused"), None],
            Ok(None), &[NeuralEngine, NeuralEngine]) },
        PinRow { waits: false, announced: &[NeuralEngine], no_rung: Some("neural-engine: no ne"),
            ..pin_row("an absent pinned unit is no rung", NeuralEngine, [absent("no ne"), None],
            Err(WalkFailure::NoRung("neural-engine: no ne".into())), &[NeuralEngine]) },
        PinRow { entries: [Unreadable, Unreadable], announced: &[NeuralEngine],
            no_rung: Some("neural-engine: model cache directory could not be created at /x: denied"),
            ..pin_row("unreadable pin fails with the cache cause", NeuralEngine,
            [absent("model cache directory could not be created at /x: denied"), None],
            Err(WalkFailure::NoRung("neural-engine: model cache directory could not be created at /x: denied".into())), &[NeuralEngine]) },
        PinRow { entries: [Unreadable, Unreadable], announced: &[NeuralEngine], outcome: Some(CompileOutcome::Compiled),
            ..pin_row("unreadable pin compiles", NeuralEngine, [None, None], Ok(None), &[NeuralEngine]) },
        PinRow { barred: true, waits: false, ..pin_row("the pin's own bar still bars", Gpu, [None, None], barred(), &[]) },
        PinRow { entries: [InPlace, Missing], waits: false, announced: &[NeuralEngine], outcome: Some(CompileOutcome::Compiled),
            ..pin_row("an asset failure in place retries through compiling", NeuralEngine, [asset("bad graph"), None],
            Ok(None), &[NeuralEngine, NeuralEngine]) },
        PinRow { waits: false, announced: &[Gpu], ..pin_row("an asset failure on the pin ends failed", Gpu, [asset("bad graph"), None],
            Err(WalkFailure::Failed("bad graph".into())), &[Gpu]) },
        PinRow { entries: [InPlace, InPlace], waits: false, outcome: Some(CompileOutcome::AlreadyCompiled),
            ..pin_row("an in-place GPU pin is recorded below the start", Gpu, [None, None],
            Ok(Some("neural-engine: pinned compile of gpu")), &[Gpu]) },
        PinRow { entries: [ModelCompiledEntry::None; 2], outcome: Some(CompileOutcome::NothingToCompile),
            no_rung: Some("neural-engine: nothing to compile"), ..pin_row("no entry kept: no rung, its reason noted", NeuralEngine,
            [None, None], Err(WalkFailure::NoRung("neural-engine: nothing to compile".into())), &[]) },
    ];
    for row in rows {
        REFUSED.with(|cell| cell.set(row.refused));
        NOTES.with(|cell| cell.set(0));
        let announced = Rc::new(RefCell::new(Vec::new()));
        let heard = Rc::clone(&announced);
        let mut tried = Vec::new();
        let count = Cell::new(0);
        let rule = walk_rule(row.waits, NeuralEngine);
        let placements = ModelPlacements::default();
        let ((walked, outcome), captured) = crate::compile_ahead::capturing(|| crate::compile_ahead::pinned(row.pin, row.barred,
            Rc::new(move |_, unit| heard.borrow_mut().push(unit)), || {
                walk_on_ladder("m", rule, &[], &placements, |_| row.entries[count.get().min(1)], |unit| {
                    tried.push(unit);
                    REFUSED.with(|cell| cell.set(cell.get() || row.flips));
                    count.set(count.get() + 1);
                    row.script[count.get() - 1].clone().map_or(Ok(()), Err)
                })
            }));
        let expected = row.walked.clone().map(|reason| reason.map(String::from));
        assert_eq!(walked.map(|(_, placement)| placement.fallback_reason), expected, "{}: result", row.name);
        let recorded = row.walked.ok().map(|reason| ModelPlacement {
            model: "m".into(), requested_unit: NeuralEngine, unit: row.pin, fallback_reason: reason.map(String::from) });
        assert_eq!(placements.all(), recorded.into_iter().collect::<Vec<_>>(), "{}: placements recorded", row.name);
        assert_eq!(tried, row.tried, "{}: units attempted", row.name);
        assert_eq!(*announced.borrow(), row.announced, "{}: announced", row.name);
        assert_eq!(NOTES.with(Cell::get), row.notes, "{}: refusals noted", row.name);
        assert_eq!(outcome, row.outcome, "{}: outcome", row.name);
        assert_eq!(captured.no_rung.as_deref(), row.no_rung, "{}: no rung noted", row.name);
    }
}
