import Foundation

public struct FactTemplateLibrary: Sendable {
    public static let catalogID = "arctic-template-selector-v1"
    /// Highest assignable template bit. `kg_facts.template_bitmap` is an Int64
    /// and bit 63 is its sign bit, so templates use 0...62.
    public static let maximumBit = 62
    /// The template library schema this product reads (contract 2.0.0:
    /// shapes, slots, `fixed`, `extras`, `slot_map`, projection over slots).
    public static let schemaVersion = 2
    public let templates: [String: FactTemplateDefinition]
    public let digest: String
    /// Loads every `*.json` definition in `directory`. Each file's
    /// `schema_version` and `template` are read first, so a library written
    /// for another schema is refused by name (`mixedSchemaVersions`,
    /// `unsupportedSchemaVersion`) rather than as undecodable. Unreadable files
    /// and undecodable definitions (including one without `bit`) refuse the
    /// whole library with `FactTemplateLibraryError.invalidLibrary`.
    public init(directory: URL, digest: String) throws {
        struct Header: Decodable {
            let schemaVersion: Int, template: String
            enum CodingKeys: String, CodingKey { case schemaVersion = "schema_version", template }
        }
        let files: [Data]
        let headers: [Header]
        do {
            files = try FileManager.default.contentsOfDirectory(at: directory, includingPropertiesForKeys: nil)
                .filter { $0.pathExtension == "json" }.sorted { $0.lastPathComponent < $1.lastPathComponent }
                .map { try Data(contentsOf: $0) }
            headers = try files.map { try JSONDecoder().decode(Header.self, from: $0) }
        } catch {
            throw FactTemplateLibraryError.invalidLibrary("unreadable template library: \(error)")
        }
        if let refusal = Self.versionRefusal(headers.map { ($0.template, $0.schemaVersion) }) { throw refusal }
        let definitions: [FactTemplateDefinition]
        do {
            definitions = try files.map { try JSONDecoder().decode(FactTemplateDefinition.self, from: $0) }
        } catch {
            throw FactTemplateLibraryError.invalidLibrary("unreadable template library: \(error)")
        }
        try self.init(definitions: definitions, digest: digest)
    }
    /// Validates, first refusal wins: a non-empty library and digest; one
    /// schema version, and it is `schemaVersion` (`versionRefusal`); structure;
    /// bits: every bit in 0...62 (checked in template-name order) and no bit
    /// shared (checked in bit order); each template's shape in template-name
    /// order (`shapeRefusal`); each template's projection block in
    /// template-name order (`projectionRefusal`). Throws `FactTemplateLibraryError`.
    public init(definitions: [FactTemplateDefinition], digest: String) throws {
        func identifier(_ name: String) -> Bool { !name.isEmpty && name.utf8.allSatisfy { (97...122).contains($0) || (48...57).contains($0) || $0 == 95 } }
        func valid(_ layout: FactTemplateFields) -> Bool {
            let aliases=layout.modelFieldAliases ?? [:]
            let modelFields=layout.fields.map { aliases[$0] ?? $0 }
            return Set(aliases.keys).isSubset(of:Set(layout.fields))
            && modelFields.allSatisfy { !$0.trimmingCharacters(in:.whitespacesAndNewlines).isEmpty }
            && Set(modelFields).count == modelFields.count
            && (layout.modelListAlias.map { !$0.trimmingCharacters(in:.whitespacesAndNewlines).isEmpty } ?? true)
            && !layout.fields.isEmpty && Set(layout.fields).count == layout.fields.count && layout.fields.allSatisfy(identifier)
            && Set(layout.fieldTypes.keys) == Set(layout.fields) && layout.fieldTypes.values.allSatisfy { $0 == "string" }
            && !layout.requiredFields.isEmpty && Set(layout.requiredFields).isSubset(of: Set(layout.fields))
            && (layout.requiredAnyOf ?? []).allSatisfy { !$0.isEmpty && Set($0).isSubset(of: Set(layout.fields)) }
        }
        guard !definitions.isEmpty, !digest.isEmpty else { throw FactTemplateLibraryError.invalidLibrary("empty template library") }
        if let refusal = Self.versionRefusal(definitions.map { ($0.template, $0.schemaVersion) }) { throw refusal }
        guard Set(definitions.map(\.template)).count == definitions.count,
              definitions.allSatisfy({ d in identifier(d.template) && !d.parent.isEmpty
                  && valid(.init(fields:d.fields,fieldTypes:d.fieldTypes,requiredFields:d.requiredFields,requiredAnyOf:d.requiredAnyOf,modelListAlias:d.modelListAlias,modelFieldAliases:d.modelFieldAliases))
                  && d.variants.allSatisfy { identifier($0.key) && valid($0.value) } }) else {
            throw FactTemplateLibraryError.invalidLibrary("invalid template library")
        }
        let byName = definitions.sorted { $0.template < $1.template }
        if let bad = byName.first(where: { !(0...Self.maximumBit).contains($0.bit) }) {
            throw FactTemplateLibraryError.invalidBit(template: bad.template, bit: bad.bit)
        }
        let holders = Dictionary(grouping: byName, by: \.bit)
        if let shared = holders.keys.sorted().first(where: { holders[$0]!.count > 1 }) {
            throw FactTemplateLibraryError.duplicateBit(bit: shared, templates: holders[shared]!.map(\.template))
        }
        if let refusal = byName.lazy.compactMap(Self.shapeRefusal).first { throw refusal }
        if let refusal = byName.lazy.compactMap(Self.projectionRefusal).first { throw refusal }
        templates = Dictionary(uniqueKeysWithValues: definitions.map { ($0.template,$0) }); self.digest = digest
    }
    /// The same library with every template's variants removed, for a selector
    /// that names templates only: each template renders with its base fields
    /// and yields no variant. Digest and bits are unchanged.
    public func withoutVariants() throws -> FactTemplateLibrary {
        try FactTemplateLibrary(definitions: templates.values.map(\.withoutVariants), digest: digest)
    }
    /// The loaded template-to-bit table.
    public var templateBits: [String: Int] { templates.mapValues(\.bit) }
    /// Refuses this library when it contradicts the bits an estate has already
    /// recorded: a recorded template must keep its bit, and a recorded bit may
    /// not pass to another template. A recorded template missing from this
    /// library is retired; its bit stays reserved. Checked in template-name
    /// order so the first refusal is deterministic.
    public func validate(recordedBits: [String: Int]) throws {
        let recordedHolder = Dictionary(recordedBits.map { ($0.value, $0.key) }, uniquingKeysWith: { min($0, $1) })
        for (template, bit) in templateBits.sorted(by: { $0.key < $1.key }) {
            if let recorded = recordedBits[template], recorded != bit {
                throw FactTemplateLibraryError.reassignedBit(template: template, recordedBit: recorded, libraryBit: bit)
            }
            if let holder = recordedHolder[bit], holder != template {
                throw FactTemplateLibraryError.bitHeldByAnotherTemplate(bit: bit, recordedTemplate: holder, libraryTemplate: template)
            }
        }
    }
    public func layout(_ selection: FactTemplateSelection) throws -> FactTemplateFields {
        guard let value = templates[selection.template]?.layout(variant: selection.variant) else { throw FactExtractionError.invalidRequest("unknown template/variant: \(selection.key)") }
        return value
    }
}
