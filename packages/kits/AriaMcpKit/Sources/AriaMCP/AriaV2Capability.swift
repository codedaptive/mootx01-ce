// AriaV2Capability.swift — a named build capability.

import AriaMCPWire

/// A named capability that can be supplied by the selected build.
public struct AriaV2Capability: Sendable, Hashable, Equatable, RawRepresentable {
    public let rawValue: String

    public init(rawValue: String) {
        precondition(!rawValue.isEmpty, "A v2 capability must not be empty.")
        self.rawValue = rawValue
    }
}
