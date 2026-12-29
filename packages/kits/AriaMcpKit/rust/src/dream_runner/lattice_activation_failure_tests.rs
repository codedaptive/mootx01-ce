// codechi:test rit
use super::lattice_activation_failure;
use crate::dream_runner::DreamRunError;
use genius_locus_kit::GeniusLocusKitError;

#[test]
fn lattice_activation_failure_maps_the_estate_state() {
    let rows = [
        ("closed estate", "estate not open", Err(GeniusLocusKitError::EstateNotOpen { estate_uuid: [1; 16] }),
            DreamRunError::EstateNotOpen { estate_uuid: [1; 16], step: "lattice score" }),
        ("open estate", "invalid filing policy", Ok(()),
            DreamRunError::LatticeScorerActivation("invalid filing policy".to_string())),
        ("other error", "invalid filing policy", Err(GeniusLocusKitError::InvalidLatticeRegion { low: 5, high: 1 }),
            DreamRunError::LatticeScorerActivation("invalid filing policy".to_string())),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, text, estate, expected)| {
            let got = lattice_activation_failure(text.to_string(), estate);
            (got != expected).then(|| format!("{name}: got {got:?}, expected {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "failing rows:\n{}", failures.join("\n"));
}
