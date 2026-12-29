// AriaV2OperationIdentity.swift — the stable policy identity of a v2 operation.

import AriaMCPWire

/// A stable identity for a v2 operation.  It deliberately differs
/// from the public tool name so an operation can retain its policy identity
/// across a presentation change.
public struct AriaV2OperationIdentity: Sendable, Hashable, Equatable, RawRepresentable {
    public let rawValue: String

    public init(rawValue: String) {
        precondition(!rawValue.isEmpty, "A v2 operation identity must not be empty.")
        self.rawValue = rawValue
    }
}
