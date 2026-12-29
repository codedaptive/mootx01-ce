import Foundation

public struct RuntimeScore: Sendable, Equatable {
    public let labelID: String; public let value: Double
    /// Stores the score as given. A non-finite `value` in a returned classification is
    /// refused by `classify(request:session:)`.
    public init(labelID: String, value: Double) { self.labelID = labelID; self.value = value }
}
