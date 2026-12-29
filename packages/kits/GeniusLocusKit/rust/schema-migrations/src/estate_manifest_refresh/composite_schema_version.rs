// The composite GLK schema version the manifest records.

/// The composite GLK schema version (the live sum of the component
/// declarations), as the manifest records it.
pub fn composite_schema_version() -> u32 {
    u32::try_from(genius_locus_kit::hydration::composite_schema().version)
        .expect("the composite schema version is non-negative")
}
