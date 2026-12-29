use super::*;

/// `db unmount <name>`: remove a registered estate from the catalog's mounted
/// list. The active estate is always mounted and cannot be removed from the list.
/// A running resident stops serving the estate at its next start, not now.
pub(super) fn unmount(value: &str) -> Result<(), String> {
    let mut catalog = open_catalog()?;
    let selector = EstateSelector::parse(value).map_err(|_| unregistered_message(value))?;
    if selector.path.is_some() {
        return Err(format!("`db unmount` takes a registered name: '{value}'."));
    }
    let name = selector.name;
    if catalog.record_named(&name).is_none() {
        return Err(unregistered_message(&name));
    }
    if catalog.active().name == name {
        return Err(format!(
            "'{name}' is the active estate and is always mounted; make another estate active with `mootx01 db open` first."
        ));
    }
    if !catalog.is_mounted(&name) {
        println!("Estate '{name}' is not mounted.");
        return Ok(());
    }
    catalog.unmount(&name).map_err(|e| e.to_string())?;
    println!("Unmounted estate '{name}'. A running resident stops serving it at its next start.");
    Ok(())
}
