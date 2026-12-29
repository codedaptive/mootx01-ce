/// The settings directory `record` uses: its own directory for a transient
/// record (an unregistered `--db` path), the product configuration directory
/// for a registered one, whether opened by catalog or by `--db`. The encoder settings
/// and the other boot-only keys live there.
pub fn settings_directory_for(record: &genius_locus_kit::EstateRecord) -> std::path::PathBuf {
    match record.kind {
        genius_locus_kit::EstateRecordKind::Transient => record.directory.clone(),
        genius_locus_kit::EstateRecordKind::Registered => moot_product_identity::storage::configuration_directory(),
    }
}
