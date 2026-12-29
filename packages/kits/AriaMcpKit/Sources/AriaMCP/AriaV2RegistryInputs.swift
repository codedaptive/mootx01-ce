// AriaV2RegistryInputs.swift — the inputs that choose the visible operation set.

import AriaMCPWire

/// The explicit inputs used to choose the visible v2 operation set.
public struct AriaV2RegistryInputs: Sendable, Equatable {
    public let buildID: String
    public let lane: AriaV2VisibilityLane
    public let capabilities: Set<AriaV2Capability>

    public init(
        buildID: String,
        lane: AriaV2VisibilityLane,
        capabilities: Set<AriaV2Capability>
    ) {
        self.buildID = buildID
        self.lane = lane
        self.capabilities = capabilities
    }
}
