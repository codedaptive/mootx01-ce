// AriaV2VisibilityLane.swift — a catalog visibility lane.

import AriaMCPWire

/// A visibility lane evaluated while constructing the effective catalog.
public struct AriaV2VisibilityLane: Sendable, Hashable, Equatable, RawRepresentable {
    public static let `public` = AriaV2VisibilityLane(rawValue: "public")
    public static let firstParty = AriaV2VisibilityLane(rawValue: "first_party")

    public let rawValue: String

    public init(rawValue: String) {
        precondition(!rawValue.isEmpty, "A v2 visibility lane must not be empty.")
        self.rawValue = rawValue
    }
}
