/// The estate file a SQLite record opens, as the text the registry takes, after
/// making sure the record's directory exists. Shared by `ServerConfig::for_estate`
/// (the default estate) and `EstateRegistry::open_mount` (a mount), so both
/// follow one set of rules.
///
/// The directory is the record's own; it is created so a first open of a fresh
/// record succeeds. Under the frozen posture nothing is created: a frozen open
/// never writes, and a missing estate is then refused by the open itself.
pub(crate) fn sqlite_estate_path(
    record: &genius_locus_kit::EstateRecord,
    frozen: bool,
) -> Result<String, String> {
    if !frozen {
        std::fs::create_dir_all(&record.directory).map_err(|e| {
            format!("aria-mcp: cannot create the estate directory {}: {e}", record.directory.display())
        })?;
    }
    Ok(record.database_path().to_string_lossy().into_owned())
}
