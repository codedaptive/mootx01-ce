use crate::server::RuntimeEstate;

/// The settings directory an estate's host reads its settings from. Registered
/// estates use the install-wide settings directory; a `--db` path that names a
/// registered estate's directory opens that estate registered and reads the
/// install-wide settings too. A transient estate is a `--db` path that names no
/// registered estate's directory; it uses its own directory, so a benchmark
/// never consults the user's live config.json. The staged model beside the
/// executable remains the no-config fallback in both cases.
pub(super) fn settings_directory_of(estate: &RuntimeEstate) -> std::path::PathBuf {
    match estate {
        RuntimeEstate::Sqlite { record, .. }
            if record.kind == genius_locus_kit::EstateRecordKind::Transient =>
        {
            record.directory.clone()
        }
        _ => moot_product_identity::storage::configuration_directory(),
    }
}
