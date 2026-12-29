import Foundation

public struct CommunityEstateReceipt: Sendable, Equatable {
    public let estate: CommunityEstateSummary
    public let receiptID: UUID

    public init(estate: CommunityEstateSummary, receiptID: UUID) {
        self.estate = estate
        self.receiptID = receiptID
    }
}
