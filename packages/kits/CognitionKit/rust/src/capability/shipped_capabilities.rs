use super::NeuronKitCapability;

/// The full set of NeuronKit capabilities shipped in the in-tree NeuronKit,
/// the default host set a recipe is checked against. Equal to
/// `NeuronKitCapability::ALL`, since every declared capability maps to a
/// shipped surface.
pub fn shipped_capabilities() -> Vec<NeuronKitCapability> {
    NeuronKitCapability::ALL.to_vec()
}
