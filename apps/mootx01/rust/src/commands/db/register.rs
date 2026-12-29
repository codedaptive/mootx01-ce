use super::*;

pub(super) fn register(value: &str) -> Result<(), String> {
    let mut catalog = open_catalog()?;
    // A missing or unreadable manifest does not make a registered estate
    // available for registration, so ask the owner before inspecting it.
    if let Some(record) = catalog.registered_record_selecting(value).map_err(|e| e.to_string())? {
        return Err(format!("an estate named '{}' is already registered", record.name));
    }
    let selector = EstateSelector::parse(value).map_err(|e| e.to_string())?;
    let record = record_for(&catalog, &selector);
    EstateCatalog::refuse_inside_install_tree(&record.directory).map_err(|e| e.to_string())?;
    if !record.manifest_path().exists() {
        return Err(missing_manifest_message(&record));
    }
    // Names this estate, files inside, no redirects.
    EstateCatalog::read_manifest(&record).map_err(|e| e.to_string())?;
    catalog
        .register(&record.name, &record.directory, EstateBackend::Sqlite)
        .map_err(|e| e.to_string())?;
    println!("Registered estate '{}' at {}.", record.name, record.directory.display());
    Ok(())
}
