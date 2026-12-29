use super::*;

/// `db mount <name>`: add a registered estate to the catalog's mounted list. A
/// resident started after this serves the estate beside the active one. The
/// catalog is the only thing written: the estate's files are untouched, and no
/// running resident is signalled.
pub(super) fn mount(value: &str) -> Result<(), String> {
    let mut catalog = open_catalog()?;
    let selector = EstateSelector::parse(value).map_err(|_| unregistered_message(value))?;
    if selector.path.is_some() {
        return Err(format!(
            "`db mount` takes a registered name; register '{value}' first with `mootx01 db register`."
        ));
    }
    let Some(record) = catalog.record_named(&selector.name).cloned() else {
        return Err(unregistered_message(&selector.name));
    };
    // Checked before the manifest: an estate already mounted changes nothing,
    // even when its manifest has since gone.
    if catalog.is_mounted(&record.name) {
        println!("Estate '{}' is already mounted.", record.name);
        return Ok(());
    }
    if !record.manifest_path().exists() {
        return Err(missing_manifest_message(&record));
    }
    catalog.mount(&record.name).map_err(|e| e.to_string())?;
    println!("Mounted estate '{}'. A running resident serves it from its next start.", record.name);
    Ok(())
}
