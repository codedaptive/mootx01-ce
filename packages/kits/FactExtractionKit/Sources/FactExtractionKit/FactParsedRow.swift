import Foundation

/// One accepted row of a Tiny output as the parser accepted it: its template
/// fields (fixed fields set) and its evidence quote.
public struct FactParsedRow: Sendable, Equatable {
    public let fields: [String: String]
    public let evidence: String
    public init(fields: [String: String], evidence: String) { self.fields = fields; self.evidence = evidence }
}
