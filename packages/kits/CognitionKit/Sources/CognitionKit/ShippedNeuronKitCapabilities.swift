import Foundation

/// The full set of capabilities shipped in the in-tree kits (NeuronKit +
/// SubstrateML). This is the default host set a recipe is checked against
/// when the caller supplies no narrower one.
///
/// It equals `NeuronKitCapability.allCases` because every case maps to a
/// shipped surface. The seam lets a host on a reduced kit version pass a
/// narrower set, so recipes that need a missing surface fail at the gate.
public let shippedNeuronKitCapabilities: Set<NeuronKitCapability> =
    Set(NeuronKitCapability.allCases)
