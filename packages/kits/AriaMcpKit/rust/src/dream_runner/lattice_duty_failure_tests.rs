// codechi:test rit
use super::lattice_duty_failure;
use crate::dream_runner::{DreamDutyRefusal, DreamRunError};
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::GeniusLocusKitError;

#[test]
fn lattice_duty_failure_maps_the_error() {
    let rows = [
        ("refusal", GeniusLocusKitError::CounterExhausted,
            DreamRunError::DutyRefused(DreamDutyRefusal { kind: DutyKind::LatticeScore, error: GeniusLocusKitError::CounterExhausted })),
        ("estate not open", GeniusLocusKitError::EstateNotOpen { estate_uuid: [1; 16] },
            DreamRunError::EstateNotOpen { estate_uuid: [1; 16], step: "lattice score" }),
        ("other error", GeniusLocusKitError::InvalidLatticeRegion { low: 5, high: 1 },
            DreamRunError::LatticeDuty(GeniusLocusKitError::InvalidLatticeRegion { low: 5, high: 1 })),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, error, expected)| {
            let got = lattice_duty_failure(error);
            (got != expected).then(|| format!("{name}: got {got:?}, expected {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "failing rows:\n{}", failures.join("\n"));
}
