/// Why a template library was refused. Structural refusals keep one
/// `InvalidLibrary` case; the schema-version cases say which schema the
/// library was written for, the bit cases name the templates and bits involved
/// (ADR-037), the shape and projection cases name the template whose shape or
/// `projection` block is wrong (contract 2.0.0 C1b, C15). Separate from
/// `FactExtractionError`, whose cases are a wire vocabulary. Mirrors Swift
/// `FactTemplateLibraryError`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FactTemplateLibraryError {
    /// Empty library or digest, duplicate template, bad identifier, bad field
    /// layout, an undecodable definition or an unreadable directory.
    #[error("invalid template library: {0}")]
    InvalidLibrary(String),
    /// The definitions carry more than one `schema_version` (`versions`
    /// ascending). A library is written for one schema.
    #[error("template library mixes schema versions {versions:?}")]
    MixedSchemaVersions { versions: Vec<i64> },
    /// Every definition carries `version`, which is not the schema this
    /// product reads (`FactTemplateLibrary::SCHEMA_VERSION`); `template` is the
    /// first by name. A package built with an older library must be re-exported.
    #[error("template library schema_version {version} (template {template}) is not supported; this product reads schema_version 2")]
    UnsupportedSchemaVersion { template: String, version: i64 },
    /// `fields` is not exactly the shape's slots in order, then `extras` in order.
    #[error("template {template}'s fields are not its shape's slots followed by its extras")]
    ShapeFields { template: String },
    /// `required_fields` is not exactly the shape's required fields.
    #[error("template {template}'s required fields are not its shape's")]
    ShapeRequired { template: String },
    /// A `fixed` key that is not a slot, or whose word is blank.
    #[error("template {template} fixes {field}, which is not a slot or has a blank word")]
    FixedField { template: String, field: String },
    /// A `slot_map` key that is not a slot, is fixed, or has no source field.
    #[error("template {template}'s slot_map entry {slot} is not an unfixed slot with a source field")]
    SlotMap { template: String, slot: String },
    /// A bit outside 0..=62. Bit 63 is the i64 sign bit and is never assigned.
    #[error("template {template} has bit {bit}, outside 0..=62")]
    InvalidBit { template: String, bit: i64 },
    /// Two or more definitions carry the same bit; `templates` is sorted.
    #[error("bit {bit} is carried by {templates:?}")]
    DuplicateBit { bit: i64, templates: Vec<String> },
    /// A template the estate recorded carries a different bit in this library.
    #[error("template {template} was recorded with bit {recorded_bit}; the library gives it {library_bit}")]
    ReassignedBit { template: String, recorded_bit: i64, library_bit: i64 },
    /// This library gives a recorded bit to a template other than the one that
    /// holds it. A retired template's bit stays held by that template.
    #[error("bit {bit} is recorded for {recorded_template}; the library gives it to {library_template}")]
    BitHeldByAnotherTemplate { bit: i64, recorded_template: String, library_template: String },
    /// The template has no `projection` block.
    #[error("template {template} has no projection block")]
    ProjectionMissing { template: String },
    /// The block names a subject, object or `when` field that is not one of
    /// the template's base fields.
    #[error("template {template}'s projection names {field}, which is not one of its fields")]
    ProjectionField { template: String, field: String },
    /// The block names a predicate that is not in `FactShapeCatalog`.
    #[error("template {template}'s projection names predicate {predicate}, which is not in the fact-shape catalog")]
    ProjectionPredicate { template: String, predicate: String },
    /// A valid fact could project to an empty subject or object: the subject
    /// list or the alternatives are empty, the last subject field is not
    /// required, or no unconditional alternative has a required object field
    /// and the unconditional object fields cover no `required_any_of` group.
    #[error("template {template}'s projection can leave a valid fact without a subject or object")]
    ProjectionGuarantee { template: String },
}
