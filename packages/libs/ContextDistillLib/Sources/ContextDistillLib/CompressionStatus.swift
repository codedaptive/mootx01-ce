// The outcome status of one compression request.

import Foundation

public enum CompressionStatus: String, Sendable, Codable {
    case compressed, unchanged, compressionSkipped = "compression_skipped", budgetUnmet = "budget_unmet", unavailable
}
