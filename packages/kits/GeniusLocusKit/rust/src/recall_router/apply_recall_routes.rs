// apply_recall_routes: walks the route list and fires the first matching route.

use std::collections::BTreeMap;

use crate::recall::GLKRecallRequest;

use super::RECALL_ROUTES;

/// Walks `RECALL_ROUTES` in order and applies the first route whose preference
/// is on and whose predicate matches the question text, then stops. A request
/// that already carries a `rerank_directive` is never re-routed: the
/// strict-transcript operation builds its own directive and must keep it. A
/// request with no question text takes no route.
///
/// `preferences` is the coordinator's resolved on/off map keyed by preference
/// key (see `EstateCoordinator::provisioned_recall_route_preferences`). A
/// route whose key is missing from the map is treated as off: the coordinator
/// resolves every key in `RECALL_ROUTES`, so a miss is a wiring fault and the
/// safe reading is not to fire.
///
/// Returns the (possibly-transformed) request and the preference key of the
/// route that fired, or `None` when no route fired.
pub fn apply_recall_routes(
    request: GLKRecallRequest,
    preferences: &BTreeMap<String, bool>,
) -> (GLKRecallRequest, Option<String>) {
    // The strict-transcript operation builds its own directive and must keep it.
    if request.rerank_directive.is_some() {
        return (request, None);
    }
    // Every predicate is over the question text; no text, no route.
    let Some(query) = request.query_text.as_deref().filter(|q| !q.is_empty()) else {
        return (request, None);
    };

    for route in RECALL_ROUTES {
        // Preference first: an off route never runs its predicate.
        if preferences.get(route.preference_key).copied() != Some(true) {
            continue;
        }
        if (route.predicate)(query) {
            let key = route.preference_key.to_string();
            return ((route.transform)(request), Some(key));
        }
    }

    (request, None)
}
