// codechi:test rit
// Unit group: FactExtractionCycleError's constructors and Display text, pure values.
use super::FactExtractionCycleError;
use genius_locus_kit::{GeniusLocusKitError, RecallLane, VerbDispatchError};

#[test]
fn fact_extraction_cycle_error_display() {
    let cases = [
        (FactExtractionCycleError::CounterExhausted, "CounterExhausted"),
        (
            FactExtractionCycleError::Failed("coordinator lock poisoned: boom".into()),
            "coordinator lock poisoned: boom",
        ),
    ];
    for (error, expected) in cases {
        assert_eq!(error.to_string(), expected, "{error:?}");
    }
}

#[test]
fn from_glk_maps_estate_not_open_without_losing_uuid() {
    let cases = [
        (
            "counter exhausted",
            GeniusLocusKitError::CounterExhausted,
            FactExtractionCycleError::CounterExhausted,
            "CounterExhausted",
        ),
        (
            "estate closed",
            GeniusLocusKitError::EstateNotOpen { estate_uuid: [1; 16] },
            FactExtractionCycleError::EstateNotOpen { estate_uuid: [1; 16], step: "fact extraction cycle" },
            "EstateNotOpen { estate_uuid: [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1] }",
        ),
        (
            "other failure",
            GeniusLocusKitError::EstateOpenFailed { detail: "disk".into() },
            FactExtractionCycleError::Failed(r#"EstateOpenFailed { detail: "disk" }"#.into()),
            r#"EstateOpenFailed { detail: "disk" }"#,
        ),
    ];
    let mut failed = Vec::new();
    for (name, error, expected, text) in cases {
        if std::panic::catch_unwind(|| {
            let actual = FactExtractionCycleError::from_glk(error);
            assert_eq!(actual, expected, "{name}");
            assert_eq!(actual.to_string(), text, "{name}: display");
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn from_preference_read_keeps_estate_not_open_with_its_step() {
    let cases = [
        (
            "estate closed",
            VerbDispatchError::EstateNotOpen { estate_uuid: [1; 16] },
            FactExtractionCycleError::EstateNotOpen { estate_uuid: [1; 16], step: "fact-extraction preference read" },
        ),
        (
            "other verb error",
            VerbDispatchError::RecallLaneUnavailable { lane: RecallLane::Corpus },
            FactExtractionCycleError::Failed("RecallLaneUnavailable { lane: Corpus }".into()),
        ),
    ];
    let failures: Vec<String> = cases
        .into_iter()
        .filter_map(|(name, error, expected)| {
            let got = FactExtractionCycleError::from_preference_read(error);
            (got != expected).then(|| format!("{name}: got {got:?}, expected {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "failing rows:\n{}", failures.join("\n"));
}

#[test]
fn from_cycle_preference_read_gives_estate_not_open_the_cycle_step() {
    let cases = [
        (
            "estate closed",
            VerbDispatchError::EstateNotOpen { estate_uuid: [2; 16] },
            FactExtractionCycleError::EstateNotOpen { estate_uuid: [2; 16], step: "fact extraction cycle" },
        ),
        (
            "other verb error",
            VerbDispatchError::RecallLaneUnavailable { lane: RecallLane::Corpus },
            FactExtractionCycleError::Failed("RecallLaneUnavailable { lane: Corpus }".into()),
        ),
    ];
    let failures: Vec<String> = cases
        .into_iter()
        .filter_map(|(name, error, expected)| {
            let got = FactExtractionCycleError::from_cycle_preference_read(error);
            (got != expected).then(|| format!("{name}: got {got:?}, expected {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "failing rows:\n{}", failures.join("\n"));
}

#[test]
fn fact_extraction_cycle_error_constructors() {
    assert_eq!(
        FactExtractionCycleError::lock_poisoned("boom"),
        FactExtractionCycleError::Failed("coordinator lock poisoned: boom".into()),
    );
}
