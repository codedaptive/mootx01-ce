pub(crate) fn require_refreshable_manifest(
    record: &genius_locus_kit::EstateRecord,
    pending: bool,
    frozen: bool,
) -> Result<(), String> {
    if frozen {
        return Ok(());
    }
    let manifest_path = record.manifest_path();
    if pending {
        return genius_locus_kit::EstateOpenPosture::manifest_encryption_of(record).map(|_| ()).map_err(|e| {
            format!("aria-mcp: estate manifest at {} could not be read: {e}", manifest_path.display())
        });
    }
    if !manifest_path.exists() {
        return Ok(());
    }
    genius_locus_kit::EstateCatalog::read_manifest(record).map(|_| ()).map_err(|e| {
        format!("aria-mcp: estate manifest at {} could not be written: {e}", manifest_path.display())
    })
}
