import Foundation

/// Verify that `available` covers every capability in `required`.
///
/// Throws `RecipeError.missingCapability` naming the FIRST required
/// capability not present in `available`, in the stable declaration
/// order of `NeuronKitCapability.allCases` so the failure is
/// deterministic. Returns normally when every requirement is met.
///
/// Recipes call this at the top of `run(...)` before any substrate
/// touch, satisfying spec B-5 (a recipe never partially executes).
public func verifyCapabilities(
    required: [NeuronKitCapability],
    available: Set<NeuronKitCapability> = shippedNeuronKitCapabilities
) throws {
    let requiredSet = Set(required)
    // Walk allCases (not the unordered Set) so the first-missing report
    // is stable across runs and platforms.
    for capability in NeuronKitCapability.allCases
    where requiredSet.contains(capability) && !available.contains(capability) {
        throw RecipeError.missingCapability(capability)
    }
}
