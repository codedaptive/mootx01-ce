import Foundation

/// One candidate fact the judge scores: the filled template payload's
/// template, its variant (nil for a flattened library, which has none) and
/// its fields. The judge never sees the projected triple, because the
/// template and its fields are what the judge model is trained on.
/// Rust twin: `fact_extraction_kit::FactJudgeCandidate`.
public struct FactJudgeCandidate: Equatable, Sendable {
    public let template: String
    public let variant: String?
    public let fields: [String: String]

    /// A candidate over a payload's template, variant and fields.
    public init(template: String, variant: String?, fields: [String: String]) {
        self.template = template
        self.variant = variant
        self.fields = fields
    }
}
