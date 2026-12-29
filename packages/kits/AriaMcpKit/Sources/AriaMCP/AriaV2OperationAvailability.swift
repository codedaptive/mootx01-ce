// AriaV2OperationAvailability.swift — an operation descriptor's preconditions.

import AriaMCPWire

/// Preconditions owned by an operation descriptor.  An operation is absent
/// from the effective registry when any of these conditions is unmet.
public struct AriaV2OperationAvailability: Sendable, Equatable {
    /// An empty set accepts every build identifier.
    public let buildIDs: Set<String>
    /// An empty set accepts every visibility lane.
    public let lanes: Set<AriaV2VisibilityLane>
    public let requiredCapabilities: Set<AriaV2Capability>

    public init(
        buildIDs: Set<String> = [],
        lanes: Set<AriaV2VisibilityLane> = [],
        requiredCapabilities: Set<AriaV2Capability> = []
    ) {
        self.buildIDs = buildIDs
        self.lanes = lanes
        self.requiredCapabilities = requiredCapabilities
    }

    public func isSatisfied(by inputs: AriaV2RegistryInputs) -> Bool {
        (buildIDs.isEmpty || buildIDs.contains(inputs.buildID))
            && (lanes.isEmpty || lanes.contains(inputs.lane))
            && requiredCapabilities.isSubset(of: inputs.capabilities)
    }
}
