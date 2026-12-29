use super::*;

/// The refusal for an estate whose manifest is gone. `db register` and `db mount`
/// print the same text.
pub(super) fn missing_manifest_message(record: &EstateRecord) -> String {
    format!(
        "no estate at {}: its {} is missing",
        record.directory.display(),
        EstateCatalogNames::MANIFEST
    )
}
