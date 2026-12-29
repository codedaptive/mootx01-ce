import Foundation

/// A template's output shape (contract 2.0.0 C1b): the slots its extractor
/// fills. A template's fields are its shape's slots, in order, then its
/// `extras`. The Rust twin is `FactTemplateShape` in `rust/src/fact_template.rs`.
public enum FactTemplateShape: String, Codable, Equatable, Sendable {
    /// A property of a subject: `subject`, `value` (both required), `qualifier`.
    case factoid
    /// Something done: `actor`, `action` (required), `object`, `when`, `where`, `outcome`.
    case fact
    /// The shape's slots in order: the first fields of every template of this shape.
    public var slots: [String] {
        switch self {
        case .factoid: ["subject", "value", "qualifier"]
        case .fact: ["actor", "action", "object", "when", "where", "outcome"]
        }
    }
    /// The fields a template of this shape requires: exactly these.
    public var requiredFields: [String] {
        switch self {
        case .factoid: ["subject", "value"]
        case .fact: ["action"]
        }
    }
}
