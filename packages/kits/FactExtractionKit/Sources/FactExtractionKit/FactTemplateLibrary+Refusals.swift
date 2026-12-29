import Foundation

extension FactTemplateLibrary {
    /// Why definitions carrying these `(template, schema_version)` pairs are
    /// not one library of `schemaVersion`, nil when they are: more than one
    /// version is `mixedSchemaVersions`; otherwise a version other than
    /// `schemaVersion` is `unsupportedSchemaVersion` naming the first template
    /// by name.
    static func versionRefusal(_ versions: [(template: String, version: Int)]) -> FactTemplateLibraryError? {
        let distinct = Set(versions.map(\.version)).sorted()
        if distinct.count > 1 { return .mixedSchemaVersions(versions: distinct) }
        guard let version = distinct.first, version != schemaVersion,
              let first = versions.map(\.template).min() else { return nil }
        return .unsupportedSchemaVersion(template: first, version: version)
    }
    /// Why `definition`'s shape is refused, nil when it is valid. Checked in
    /// this order: `fields` is exactly the shape's slots in order, then
    /// `extras` in order; `required_fields` is exactly the shape's required
    /// fields; every `fixed` key (in key order) is a slot with a word that is
    /// not blank; every `slot_map` key (in key order) is a slot that is not
    /// fixed and has at least one source field. The model lab's reference
    /// generator `shapes.v4_spec` writes every template this way.
    static func shapeRefusal(_ definition: FactTemplateDefinition) -> FactTemplateLibraryError? {
        let name = definition.template, slots = definition.shape.slots
        guard definition.fields == slots + definition.extras else { return .shapeFields(template: name) }
        guard definition.requiredFields.count == definition.shape.requiredFields.count,
              Set(definition.requiredFields) == Set(definition.shape.requiredFields) else {
            return .shapeRequired(template: name)
        }
        if let bad = definition.fixed.keys.sorted().first(where: {
            !slots.contains($0) || definition.fixed[$0]!.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
        }) { return .fixedField(template: name, field: bad) }
        if let bad = definition.slotMap.keys.sorted().first(where: {
            !slots.contains($0) || definition.fixed[$0] != nil || definition.slotMap[$0]!.isEmpty
        }) { return .slotMap(template: name, slot: bad) }
        return nil
    }
    /// Why `definition`'s projection block is refused, nil when it is valid.
    /// Checked in this order: the block is present; every subject, object and
    /// `when` field (in block order) is a base field; every predicate (in block
    /// order) is in `FactShapeCatalog`; the guarantee holds. The guarantee is
    /// what makes every valid fact storable: the last subject field is
    /// required, so some subject is always filled; and some alternative
    /// without `when` has a required object field, or the unconditional object
    /// fields cover a whole `required_any_of` group, so some object is always
    /// filled. The block is checked against the base field set, which is what
    /// `withoutVariants` renders.
    static func projectionRefusal(_ definition: FactTemplateDefinition) -> FactTemplateLibraryError? {
        let name = definition.template
        guard let rule = definition.projection else { return .projectionMissing(template: name) }
        let fields = Set(definition.fields)
        let named = rule.subject + rule.predicates.flatMap { [$0.object] + ($0.when.map { [$0.field] } ?? []) }
        if let bad = named.first(where: { !fields.contains($0) }) { return .projectionField(template: name, field: bad) }
        if let bad = rule.predicates.first(where: { FactShapeCatalog.shape(forPredicate: $0.predicate) == nil }) {
            return .projectionPredicate(template: name, predicate: bad.predicate)
        }
        let required = Set(definition.requiredFields)
        let unconditional = Set(rule.predicates.filter { $0.when == nil }.map(\.object))
        guard let last = rule.subject.last, required.contains(last),
              !unconditional.isDisjoint(with: required)
                || (definition.requiredAnyOf ?? []).contains(where: { !$0.isEmpty && Set($0).isSubset(of: unconditional) }) else {
            return .projectionGuarantee(template: name)
        }
        return nil
    }
}
