// One lossless dependency-group passage view.

import Foundation

/// Prototype lossless dependency-group view. Spans use half-open Unicode scalar
/// offsets into the frozen input; budgets and returnedBytes count UTF-8 bytes.
public struct PassageViewResult: Codable, Equatable, Sendable {
    public let version: String
    public let text: String
    public let continuation: String
    public let fullText: String
    public let complete: Bool
    public let budgetHonored: Bool
    public let budget: Int
    public let returnedBytes: Int
    public let spans: [[Int]]
    public let groupOrder: [Int]
    enum CodingKeys: String, CodingKey {
        case version, text, continuation, complete, budget, spans
        case fullText = "full_text", budgetHonored = "budget_honored"
        case returnedBytes = "returned_bytes", groupOrder = "group_order"
    }
}
