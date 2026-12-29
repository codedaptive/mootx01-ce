use uuid::Uuid;

use super::v2_ceiling_source::V2CeilingSource;
use super::v2_core_memory_dependencies::V2CoreMemoryDependencies;
use super::v2_memory_operation_context::V2MemoryOperationContext;
use super::v2_sensitivity::V2Sensitivity;

/// The call's context, with its ceiling taken from `source` at the one
/// instant `now_millis` records. Under `LiveGrant`, `grant_id` is the live
/// grant the ceiling comes from, read in the same instant, and the
/// read-under-grant failure line names it; `Fixed` carries no grant.
pub(super) fn context_for(estate_id: Option<Uuid>, dependencies: &V2CoreMemoryDependencies<'_>, source: V2CeilingSource) -> V2MemoryOperationContext {
    let now_millis = dependencies.clock.now_millis();
    let (sensitivity_ceiling, grant_id) = match source {
        V2CeilingSource::LiveGrant => {
            let live_grant = dependencies.sensitivity_ledger.live_grant(now_millis);
            (live_grant.map(|(value, _)| match value { locus_kit::adjectives::AdjectiveSensitivity::Normal => V2Sensitivity::Normal, locus_kit::adjectives::AdjectiveSensitivity::Elevated => V2Sensitivity::Elevated, locus_kit::adjectives::AdjectiveSensitivity::Restricted => V2Sensitivity::Restricted, locus_kit::adjectives::AdjectiveSensitivity::Secret => V2Sensitivity::Secret }), live_grant.map(|(_, id)| id))
        }
        V2CeilingSource::Fixed(ceiling) => (ceiling, None),
    };
    V2MemoryOperationContext { estate_id, caller_identity: dependencies.caller_identity.to_owned(), now_millis, grant_id, sensitivity_ceiling }
}
