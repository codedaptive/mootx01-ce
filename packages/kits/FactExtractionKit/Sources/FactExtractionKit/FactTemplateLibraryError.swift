import Foundation

/// Why a template library was refused. Structural refusals keep one
/// `invalidLibrary` case; the schema-version cases say which schema the
/// library was written for, the bit cases name the templates and bits involved
/// so a host can say which assignment is wrong (ADR-037), the shape cases and
/// the projection cases name the template whose shape or `projection` block is
/// wrong (contract 2.0.0 C1b, C15). A separate type from `FactExtractionError`,
/// whose cases are a wire vocabulary.
public enum FactTemplateLibraryError: Error, Sendable, Equatable {
    /// Empty library or digest, duplicate template, bad identifier, bad field
    /// layout, an undecodable definition or an unreadable directory.
    case invalidLibrary(String)
    /// The definitions carry more than one `schema_version` (`versions`
    /// ascending). A library is written for one schema.
    case mixedSchemaVersions(versions: [Int])
    /// Every definition carries `version`, which is not the schema this
    /// product reads (`FactTemplateLibrary.schemaVersion`); `template` is the
    /// first by name. A package built with an older library must be re-exported.
    case unsupportedSchemaVersion(template: String, version: Int)
    /// `fields` is not exactly the shape's slots in order, then `extras` in order.
    case shapeFields(template: String)
    /// `required_fields` is not exactly the shape's required fields.
    case shapeRequired(template: String)
    /// A `fixed` key that is not a slot, or whose word is blank.
    case fixedField(template: String, field: String)
    /// A `slot_map` key that is not a slot, is fixed, or has no source field.
    case slotMap(template: String, slot: String)
    /// A bit outside 0...62. Bit 63 is the Int64 sign bit and is never assigned.
    case invalidBit(template: String, bit: Int)
    /// Two or more definitions carry the same bit; `templates` is sorted.
    case duplicateBit(bit: Int, templates: [String])
    /// A template the estate recorded carries a different bit in this library.
    case reassignedBit(template: String, recordedBit: Int, libraryBit: Int)
    /// This library gives a recorded bit to a template other than the one
    /// that holds it. A retired template's bit stays held by that template.
    case bitHeldByAnotherTemplate(bit: Int, recordedTemplate: String, libraryTemplate: String)
    /// The template has no `projection` block.
    case projectionMissing(template: String)
    /// The block names a subject, object or `when` field that is not one of the
    /// template's base fields.
    case projectionField(template: String, field: String)
    /// The block names a predicate that is not in `FactShapeCatalog`.
    case projectionPredicate(template: String, predicate: String)
    /// A valid fact could project to an empty subject or object: the subject
    /// list or the alternatives are empty, the last subject field is not
    /// required, or no unconditional alternative has a required object field
    /// and the unconditional object fields cover no `required_any_of` group.
    case projectionGuarantee(template: String)
}
