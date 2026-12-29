// AriaV2OperationEffect.swift — the public read/write consequence categories.

import AriaMCPWire

/// The two public consequence categories a v2 call reports in metadata.
public enum AriaV2OperationEffect: String, Sendable, Equatable, CaseIterable {
    case read
    case write
}
