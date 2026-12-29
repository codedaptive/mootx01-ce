import Foundation
import CryptoKit
import PersistenceKit

public struct FactDerivationPublicationContext: Sendable {
    public let resultID: String
    public let workKeyDigest: String
    public let sourceRevisionDigest: String
    public let expectedContentKind: Int
    public let sourceComplete: Bool
    /// The canonical value of each typed fact, keyed by fact id (the stored
    /// form, `FactCanonicalValueStore`). `DrawerStore.publishExtractedFacts`
    /// writes it for a new fact and for a refreshed active one, and leaves a
    /// withdrawn row's value alone (LOCUSKIT_SPEC § FACT_EXTRACTION, Identity
    /// refresh). Empty for an untyped result.
    public let canonicalValues: [String: KGFactCanonicalValue]
    public init(resultID: String, workKeyDigest: String, sourceRevisionDigest: String, expectedContentKind: Int, sourceComplete: Bool = true,
                canonicalValues: [String: KGFactCanonicalValue] = [:]) {
        self.resultID = resultID; self.workKeyDigest = workKeyDigest
        self.sourceRevisionDigest = sourceRevisionDigest; self.expectedContentKind = expectedContentKind
        self.sourceComplete = sourceComplete; self.canonicalValues = canonicalValues
    }
}
