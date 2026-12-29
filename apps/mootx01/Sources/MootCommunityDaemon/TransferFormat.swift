// TransferFormat.swift
// TransferFormat: a transfer-family (CORE-07) contract model, byte-shape-exact from apps/mootx01/Contracts/community-1.1/contract.json.

import Foundation
import AriaMCP

/// Wire format description. Discriminator: none — pure record.
///
/// Contract: { name: nonempty-string, recognized: boolean }
public struct TransferFormat: Sendable {
    public let name: String
    public let recognized: Bool

    public init(name: String, recognized: Bool) {
        self.name = name
        self.recognized = recognized
    }
}
