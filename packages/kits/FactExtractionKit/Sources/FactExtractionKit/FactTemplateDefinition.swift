import Foundation

/// One template of a schema_version 2 library (contract 2.0.0 C1, C1b). The
/// wire form is the model lab's `shared/templates-v4/*.json`.
public struct FactTemplateDefinition: Codable, Equatable, Sendable {
    /// The library schema this definition was written for; a loaded library's
    /// definitions all carry `FactTemplateLibrary.schemaVersion`.
    public let schemaVersion: Int
    public let template: String
    public let parent: String
    /// Factoid or fact; `fields` begins with its slots.
    public let shape: FactTemplateShape
    /// The template's permanent bit in `kg_facts.template_bitmap` (ADR-037).
    /// Required: a definition without it does not decode. A template keeps
    /// its bit for life and a retired template's bit is never reassigned, so
    /// stored masks stay readable across library versions.
    public let bit: Int
    public let fields: [String]
    public let fieldTypes: [String: String]
    public let requiredFields: [String]
    public let requiredAnyOf: [[String]]?
    public let modelListAlias: String?
    public let modelFieldAliases: [String:String]?
    public let variants: [String: FactTemplateFields]
    /// How a filled template becomes the stored fact's searchable subject,
    /// predicate and object (CONTRACT C15). Optional only so a definition
    /// without it decodes and the library can refuse it by name
    /// (`FactTemplateLibraryError.projectionMissing`); a loaded library's
    /// definitions always carry one.
    public let projection: FactTemplateProjectionRule?
    /// Slot → word for a slot the template fixes (purchase: `action` →
    /// "bought"). A fixed field is never in the extractor's prompt schema; the
    /// parser sets it from this map, and grounding skips it (the word need not
    /// appear in the text).
    public let fixed: [String: String]
    /// The template's fields that fit no slot, in order: ordinary payload
    /// fields the extractor fills, never part of the triple.
    public let extras: [String]
    /// Slot → the v3 field names that feed it, in preference order. Read only
    /// to convert a stored v3 payload (`convertedFields`).
    public let slotMap: [String: [String]]
    enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version", template, parent, shape, bit, fields, variants, projection, fixed, extras
        case fieldTypes = "field_types", requiredFields = "required_fields", requiredAnyOf = "required_any_of", modelListAlias = "model_list_alias", modelFieldAliases = "model_field_aliases", slotMap = "slot_map"
    }
    /// This definition with its variants removed, so it renders with its base
    /// fields. Used for a selector that names templates only. The projection,
    /// shape, fixed map, extras and slot map are kept: they read the base fields.
    public var withoutVariants: FactTemplateDefinition {
        FactTemplateDefinition(schemaVersion: schemaVersion, template: template, parent: parent, shape: shape, bit: bit,
            fields: fields, fieldTypes: fieldTypes, requiredFields: requiredFields, requiredAnyOf: requiredAnyOf,
            modelListAlias: modelListAlias, modelFieldAliases: modelFieldAliases, variants: [:], projection: projection,
            fixed: fixed, extras: extras, slotMap: slotMap)
    }
    /// The v4 fields of a stored payload whose fields are v3 names; nil when
    /// every key is already one of this template's fields, so the payload is
    /// v4 and stays as it is (converting it again would lose values). Contract
    /// 2.0.0 C1b, run by `mootx01 upgrade`: each `slotMap` slot takes the first
    /// source field whose value is non-empty after trimming whitespace (a field
    /// may feed two slots), each `fixed` slot takes its word, each extra is
    /// copied when non-empty after trimming, every other key is dropped, and
    /// values are copied untrimmed. Equal to
    /// the model lab's reference implementation in `shared/common/shapes.py` `to_v4`; the
    /// shared vector is `Tests/Conformance/template_v4_conversion_v1.json`. The
    /// Rust twin is `FactTemplateDefinition::converted_fields`.
    public func convertedFields(_ stored: [String: String]) -> [String: String]? {
        guard !Set(stored.keys).isSubset(of: Set(fields)) else { return nil }
        func filled(_ key: String) -> String? {
            stored[key].flatMap { $0.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty ? nil : $0 }
        }
        var converted = fixed
        for (slot, sources) in slotMap { if let value = sources.lazy.compactMap(filled).first { converted[slot] = value } }
        for extra in extras { if let value = filled(extra) { converted[extra] = value } }
        return converted
    }
    public func layout(variant: String?) -> FactTemplateFields? {
        if let variant { return variants[variant] }
        guard variants.isEmpty else { return nil }
        return .init(fields: fields, fieldTypes: fieldTypes, requiredFields: requiredFields, requiredAnyOf: requiredAnyOf,modelListAlias:modelListAlias,modelFieldAliases:modelFieldAliases)
    }
}
