import Foundation
import LocusKit

public struct SignalReadResult: Codable, Sendable, Equatable {
    public let resultKind: String
    public let items: [SignalReadItem]
    public let readReceipt: SignalReadReceipt

    public init(resultKind: String = "sources", items: [SignalReadItem],
                readReceipt: SignalReadReceipt) {
        self.resultKind = resultKind
        self.items = items
        self.readReceipt = readReceipt
    }
}
