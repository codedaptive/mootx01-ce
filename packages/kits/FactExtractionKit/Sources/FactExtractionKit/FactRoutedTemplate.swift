import Foundation

/// One routed template of a record: the bin it landed in, the value it is
/// ordered by within the bin, and the span the trusted variant scored highest.
public struct FactRoutedTemplate: Sendable, Equatable {
    public let template: String
    /// 1, 2 or 3.
    public let bin: Int
    /// bins mode: the trusted byte (bins 1 and 2) or the best alternative's
    /// margin byte - cut byte (bin 3). curves mode: the best `L_t + L_a`
    /// (bin 1), `L_t` (bin 2) or the best alternative's `L` (bin 3).
    public let sort: Int
    /// The index, in the record's spans, of the span giving the trusted
    /// variant's highest probability for the template (the first on ties);
    /// nil when the caller gave no spans.
    public let trustedSpan: Int?
    public init(template: String, bin: Int, sort: Int, trustedSpan: Int?) {
        self.template = template; self.bin = bin; self.sort = sort; self.trustedSpan = trustedSpan
    }
}
