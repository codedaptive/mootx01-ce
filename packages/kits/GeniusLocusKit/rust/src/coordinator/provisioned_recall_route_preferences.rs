//! `EstateCoordinator::MODES_CONFIG_KEY`: The preferences-table setting key carrying the USER-OWNED
//! modes-preference config (a JSON object; `EstateSettingKeys::MODES_CONFIG`).
//! `EstateCoordinator::CROSS_ENCODER_ROUTING_KEY`: The preferences-table setting key controlling
//! the cross-encoder recall route.
//! `EstateCoordinator::provisioned_recall_route_preferences`: Resolve the on/off preference of
//! every route in `recall_router::RECALL_ROUTES`, keyed by preference key, for
//! `apply_recall_routes`.

use super::*;

impl EstateCoordinator {
    /// The preferences-table setting key carrying the USER-OWNED
    /// modes-preference config (a JSON object; `EstateSettingKeys::MODES_CONFIG`).
    /// AriaMcpKit reads it at session start and applies it to
    /// `ModeSessionState`; an absent row reads as `ModesManifest::default()`.
    pub const MODES_CONFIG_KEY: &str = crate::estate_preference_table::EstateSettingKeys::MODES_CONFIG;

    /// The preferences-table setting key controlling the cross-encoder recall
    /// route. Values: `"on"` (default when absent) or `"off"`. Absent row,
    /// unrecognised value, or storage error all read as `true` — ON is the
    /// ruled product default. Derived from Route 1's preference key so the key
    /// the table read uses and the key the router reports are one string by
    /// construction.
    pub const CROSS_ENCODER_ROUTING_KEY: &str =
        crate::recall_router::CROSS_ENCODER_ROUTE.preference_key;

    /// Resolve the on/off preference of every route in
    /// `recall_router::RECALL_ROUTES`, keyed by preference key, for
    /// `apply_recall_routes`. One preferences-table read per route, so today
    /// exactly one read of exactly `CROSS_ENCODER_ROUTING_KEY`. Absent row,
    /// unrecognised value, a stale handle or a storage error all read as
    /// `true` — ON is the ruled product default, so an absent row cannot
    /// silently disable a route.
    pub fn provisioned_recall_route_preferences(
        &self,
        handle: &EstateHandle,
    ) -> BTreeMap<String, bool> {
        let table = self.preference_table(handle).ok();
        crate::recall_router::RECALL_ROUTES
            .iter()
            .map(|route| {
                let on = match table.as_ref() {
                    Some(table) => table.setting(route.preference_key).ok().flatten().as_deref() != Some("off"),
                    None => true,
                };
                (route.preference_key.to_string(), on)
            })
            .collect()
    }
}
