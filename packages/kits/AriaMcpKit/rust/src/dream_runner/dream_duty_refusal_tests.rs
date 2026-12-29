// codechi:test rit
use super::DreamDutyRefusal;
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::GeniusLocusKitError;

#[test]
fn dream_duty_refusal_display_names_the_duty() {
    let rows = [
        ("lattice-score", DutyKind::LatticeScore,
            "lattice-score duty refused: HLC counter exhausted: the clock cannot mint a later stamp"),
        ("subject-backfill", DutyKind::SubjectBackfill,
            "subject-backfill duty refused: HLC counter exhausted: the clock cannot mint a later stamp"),
        ("span-encode", DutyKind::SpanEncode,
            "span-encode duty refused: HLC counter exhausted: the clock cannot mint a later stamp"),
        ("chest-rebin", DutyKind::ChestRebin,
            "chest-rebin duty refused: HLC counter exhausted: the clock cannot mint a later stamp"),
        ("anomaly-sweep", DutyKind::AnomalySweep,
            "anomaly-sweep duty refused: HLC counter exhausted: the clock cannot mint a later stamp"),
        ("wing-lexicon", DutyKind::WingLexicon,
            "wing-lexicon duty refused: HLC counter exhausted: the clock cannot mint a later stamp"),
        ("room-topics", DutyKind::RoomTopics,
            "room-topics duty refused: HLC counter exhausted: the clock cannot mint a later stamp"),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|&(name, kind, expected)| {
            let line = DreamDutyRefusal { kind, error: GeniusLocusKitError::CounterExhausted }.to_string();
            (line != expected).then(|| format!("{name}: got {line:?}, expected {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "failing rows:\n{}", failures.join("\n"));
}
