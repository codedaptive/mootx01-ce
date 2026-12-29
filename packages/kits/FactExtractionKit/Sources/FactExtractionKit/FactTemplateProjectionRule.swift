import Foundation

/// A template's `projection` block (CONTRACT C15): the data that turns a filled
/// template into the stored fact's searchable subject, predicate and object.
/// The Rust twin is `FactTemplateProjectionRule` in `rust/src/fact_template.rs`;
/// the shared vector is `Tests/Conformance/template_projection_v2.json`.
public struct FactTemplateProjectionRule: Codable, Equatable, Sendable {
    /// A condition on one field: it holds when the field's value, lower-cased
    /// with whitespace runs collapsed (`FactTemplateProjection.normalized`), is
    /// one of `values`. An absent field normalises to "".
    public struct Condition: Codable, Equatable, Sendable {
        /// The field whose normalised value is tested.
        public let field: String
        /// The accepted normalised values (wire key `in`).
        public let values: [String]
        enum CodingKeys: String, CodingKey { case field, values = "in" }
        /// A condition on `field` holding for any of `values` (normalised).
        public init(field: String, values: [String]) { self.field = field; self.values = values }
    }
    /// One predicate/object alternative; `when` absent means unconditional.
    public struct Alternative: Codable, Equatable, Sendable {
        /// A `FactShapeCatalog` predicate.
        public let predicate: String
        /// The field whose value is the object.
        public let object: String
        /// The condition this alternative needs; nil is unconditional.
        public let when: Condition?
        /// An alternative giving `predicate` with `object`'s value, when `when` holds.
        public init(predicate: String, object: String, when: Condition? = nil) {
            self.predicate = predicate; self.object = object; self.when = when
        }
    }
    /// Field names in preference order; the first non-empty one is the subject.
    public let subject: [String]
    /// Alternatives in order; the first whose object field is non-empty and
    /// whose `when` holds gives the predicate and object.
    public let predicates: [Alternative]
    /// A block with `subject` fields in preference order and `predicates` alternatives in order.
    public init(subject: [String], predicates: [Alternative]) { self.subject = subject; self.predicates = predicates }

    /// The raw (unnormalised) triple for `fields`. "Non-empty" is untrimmed, the
    /// rule the storage guard uses. Empty strings when no subject
    /// field or no alternative qualifies; the predicate is empty exactly when
    /// the object is.
    public func project(_ fields: [String: String]) -> (subject: String, predicate: String, object: String) {
        func filled(_ field: String) -> String? { fields[field].flatMap { $0.isEmpty ? nil : $0 } }
        let subject = self.subject.lazy.compactMap(filled).first ?? ""
        for alternative in predicates {
            guard let object = filled(alternative.object) else { continue }
            if let when = alternative.when,
               !when.values.contains(FactTemplateProjection.normalized(fields[when.field] ?? "")) { continue }
            return (subject, alternative.predicate, object)
        }
        return (subject, "", "")
    }
}
