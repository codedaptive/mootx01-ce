/// Install the recall settings of the registry's served estate (its
/// preferences table) on the registry's coordinator (GeniusLocusKit
/// `install_recall_settings`); the MCP tools persist to the same table. A row
/// the read refuses leaves effort low and the pick score and is printed on
/// stderr.
pub fn install_recall_settings(registry: &crate::estate_registry::EstateRegistry) {
    let Ok(mut coord) = registry.coord.lock() else {
        eprintln!("mootx01 recall: the estate coordinator is unavailable; effort low, candidate pick score");
        return;
    };
    if let Err(reason) = coord.install_recall_settings(&registry.default.handle) {
        eprintln!("mootx01 recall: {reason}; effort low, candidate pick score");
    }
}
