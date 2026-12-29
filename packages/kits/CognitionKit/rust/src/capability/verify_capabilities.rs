use crate::error::RecipeError;
use super::NeuronKitCapability;

/// Verify that `available` covers every capability in `required`.
///
/// Returns `Err(RecipeError::MissingCapability(c))` naming the FIRST `c` in
/// `NeuronKitCapability::ALL` order that is required but not available;
/// returns `Ok(())` when every requirement is met (SPEC § 4, B-5 (§ 7)).
pub fn verify_capabilities(
    required: &[NeuronKitCapability],
    available: &[NeuronKitCapability],
) -> Result<(), RecipeError> {
    for cap in NeuronKitCapability::ALL {
        if required.contains(&cap) && !available.contains(&cap) {
            return Err(RecipeError::MissingCapability(cap));
        }
    }
    Ok(())
}
