// AriaV2FederatedSearchData.swift — one grant-authorized federated contribution.

import AriaMCPWire
import Foundation

public struct AriaV2FederatedSearchData: Sendable, Equatable {
    public let sourceEstateID: UUID
    public let requesterEstateID: UUID
    public let grantID: UUID
    public let results: [AriaV2CompactMemory]
}
