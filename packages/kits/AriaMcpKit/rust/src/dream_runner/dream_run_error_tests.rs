// codechi:test rit
use super::DreamRunError;
use crate::dream_runner::DreamDutyRefusal;
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::GeniusLocusKitError;

#[test]
fn dream_run_error_display() {
    let rows = [
        ("estate not open", DreamRunError::EstateNotOpen { estate_uuid: [1; 16], step: "span encode" },
            "dream: span encode failed: estate not open: 01010101-0101-0101-0101-010101010101"),
        ("estate open", DreamRunError::EstateOpen("no such file".into()),
            "dream: estate open failed: no such file"),
        ("after open", DreamRunError::AfterOpen("manifest write failed".into()),
            "dream: after-open step failed: manifest write failed"),
        ("lock poisoned", DreamRunError::CoordinatorLockPoisoned("poisoned lock".into()),
            "dream: coordinator lock poisoned: poisoned lock"),
        ("fact preference read", DreamRunError::FactExtractionPreferenceRead("Storage(\"gone\")".into()),
            "dream: fact-extraction preference read failed: Storage(\"gone\")"),
        ("duty refused",
            DreamRunError::DutyRefused(DreamDutyRefusal { kind: DutyKind::SpanEncode, error: GeniusLocusKitError::CounterExhausted }),
            "span-encode duty refused: HLC counter exhausted: the clock cannot mint a later stamp"),
        ("lattice activation", DreamRunError::LatticeScorerActivation("bad revision".into()),
            "dream: lattice scorer activation failed: bad revision"),
        ("lattice duty", DreamRunError::LatticeDuty(GeniusLocusKitError::InvalidLatticeRegion { low: 5, high: 1 }),
            "dream: lattice-score duty failed: invalid lattice region: low 5 > high 1"),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(name, error, expected)| {
            let line = error.to_string();
            (line != *expected).then(|| format!("{name}: got {line:?}, expected {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "failing rows:\n{}", failures.join("\n"));
}
