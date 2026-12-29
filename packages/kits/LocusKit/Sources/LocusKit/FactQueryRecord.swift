import Foundation

public struct FactQueryRecord: Codable, Equatable, Sendable {
    public let fact: KGFact
    public let canonicalValue: KGFactCanonicalValue
    public let source: FactSourceContext

    public init(fact: KGFact, canonicalValue: KGFactCanonicalValue, source: FactSourceContext) {
        self.fact = fact
        self.canonicalValue = canonicalValue
        self.source = source
    }
}
