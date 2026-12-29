use super::*;

pub(super) fn list() -> Result<(), String> {
    let catalog = open_catalog()?;
    println!("Estates (default location {}):", catalog.default_location.display());
    for (index, record) in catalog.records().iter().enumerate() {
        // The active estate is always mounted, so it takes the active marker alone.
        let marker = if index == 0 {
            " (active)"
        } else if catalog.is_mounted(&record.name) {
            " (mounted)"
        } else {
            ""
        };
        println!("  {}{marker}  {}", record.name, record.directory.display());
        print_encryption_pending(record, "    ");
    }
    Ok(())
}
