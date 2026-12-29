use super::*;

pub(super) fn unregister(name: &str) -> Result<(), String> {
    let mut catalog = open_catalog()?;
    let Some(record) = catalog.record_named(name).cloned() else {
        return Err(format!("no estate named '{name}' is registered. Run `mootx01 db list`."));
    };
    catalog.remove(name).map_err(|e| e.to_string())?;
    println!("Unregistered estate '{name}'; its files remain at {}.", record.directory.display());
    Ok(())
}
