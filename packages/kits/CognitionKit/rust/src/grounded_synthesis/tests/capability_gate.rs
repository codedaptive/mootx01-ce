// codechi:test zit
// GroundedSynthesis capability gate: a host missing a required capability is
// rejected before the recipe runs.
use crate::capability::{verify_capabilities, NeuronKitCapability};
use crate::error::RecipeError;

// GS-3: a host missing `synthesize` is rejected with MissingCapability (B-5).
// The test calls `verify_capabilities` directly instead of running the recipe,
// so it confirms the error variant but does not prove ordering at the recipe
// boundary.
#[test]
fn gs3_capability_gate_blocks_missing_capability() {
    // Directly exercise the gate the recipe runs first: a host offering
    // only hybridRecall cannot satisfy GroundedSynthesis.
    let err = verify_capabilities(
        &[
            NeuronKitCapability::HybridRecall,
            NeuronKitCapability::Synthesize,
        ],
        &[NeuronKitCapability::HybridRecall],
    )
    .unwrap_err();
    assert_eq!(
        err,
        RecipeError::MissingCapability(NeuronKitCapability::Synthesize)
    );
}
