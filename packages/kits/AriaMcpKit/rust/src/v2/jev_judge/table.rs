use serving_lib::JSONRPCError;

/// The served estate's preferences table, from the registry's coordinator.
pub(super) fn table(
    registry: &crate::estate_registry::EstateRegistry,
) -> Result<Option<genius_locus_kit::estate_preference_table::EstatePreferenceTable>, JSONRPCError> {
    let coord = registry.coord.lock().map_err(|_| {
        JSONRPCError::new(serving_lib::JSONRPCErrorCode::INTERNAL_ERROR, "selected estate coordinator lock poisoned")
    })?;
    Ok(coord.preference_table(&registry.default.handle).ok())
}
