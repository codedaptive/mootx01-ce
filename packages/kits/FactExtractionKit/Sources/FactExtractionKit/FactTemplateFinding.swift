import Foundation

/// One routed entry's template and confidence (contract C16 v3): a template a
/// span is routed to, and the confidence that routed it. The Rust twin is
/// `FactTemplateFinding` in `rust/src/fact_finder.rs`.
public struct FactTemplateFinding: Equatable, Sendable {
    public let template: String
    /// Always nil for the finder router, whose library is flattened; the standalone
    /// Arctic selector names a variant when its template has variant heads.
    public let variant: String?
    /// The probability that routed the entry, finite in 0...1: the trusted
    /// variant's best probability for the template under the finder router,
    /// the template's category probability under the standalone Arctic selector.
    public let confidence: Double
    public init(template: String, variant: String? = nil, confidence: Double) {
        self.template = template; self.variant = variant; self.confidence = confidence
    }
    /// The template (and variant) the extractor renders for this entry.
    public var selection: FactTemplateSelection { FactTemplateSelection(template: template, variant: variant) }
}
