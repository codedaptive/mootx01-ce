import Foundation
import GeniusLocusKit

// MARK: - DistilledSkim

/// Context saved by a skim stage applied on top of distillation.
///
/// Set on the parent field only when the caller supplies skim-omitted tokens.
/// `moot_recall_distilled` supplies none, so its output carries no skim.
public struct DistilledSkim: Sendable, Equatable, Codable {
    /// Tokens the skim stage omitted after distillation. Always non-negative.
    public let omittedTokens: Int64

    public init(omittedTokens: Int64) {
        self.omittedTokens = omittedTokens
    }
}
