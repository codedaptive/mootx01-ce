use serving_lib::JSONRPCError;

/// The registry's coordinator, refused when poisoned as every other v2
/// operation refuses it: nothing is written and nothing is reported as in
/// force.
pub(super) fn lock_coordinator(
    registry: &crate::estate_registry::EstateRegistry,
) -> Result<std::sync::MutexGuard<'_, genius_locus_kit::coordinator::EstateCoordinator>, JSONRPCError> {
    registry.coord.lock().map_err(|_| {
        JSONRPCError::new(serving_lib::JSONRPCErrorCode::INTERNAL_ERROR, "selected estate coordinator lock poisoned")
    })
}
