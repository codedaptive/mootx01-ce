use super::*;

pub(super) fn open(name: &str) -> Result<(), String> {
    let mut catalog = open_catalog()?;
    let selector = EstateSelector::parse(name).map_err(|e| e.to_string())?;
    if selector.path.is_some() {
        return Err(format!(
            "`db open` takes a registered name; register '{name}' first with `mootx01 db register`, or attach it for one invocation with `--db {name}`."
        ));
    }
    let Some(record) = catalog.record_named(&selector.name).cloned() else {
        return Err(format!("no estate named '{}' is registered. Run `mootx01 db list`.", selector.name));
    };
    catalog.activate(&selector.name).map_err(|e| e.to_string())?;
    println!("Active estate set to '{}'.", selector.name);
    print_encryption_pending(&record, "");
    Ok(())
}
