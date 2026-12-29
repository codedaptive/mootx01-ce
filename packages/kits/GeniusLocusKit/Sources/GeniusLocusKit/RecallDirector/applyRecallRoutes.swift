// applyRecallRoutes.swift — GeniusLocusKit

import CorpusKit

/// Walks `recallRoutes` in order and applies the first route whose preference
/// is on and whose predicate matches the question text, then stops. A request
/// that already carries a `rerankDirective` is never re-routed: the
/// strict-transcript operation builds its own directive and must keep it. A
/// request with no question text takes no route.
///
/// `preferences` is the director's resolved on/off map keyed by preference
/// key (see `provisionedRecallRoutePreferences(for:)`). A route whose key is
/// missing from the map is treated as off: the director resolves every key in
/// `recallRoutes`, so a miss is a wiring fault and the safe reading is not to
/// fire.
///
/// Returns the (possibly-transformed) request and the preference key of the
/// route that fired, or `nil` when no route fired.
func applyRecallRoutes(
    _ request: GLKRecallRequest,
    preferences: [String: Bool]
) -> (request: GLKRecallRequest, firedRouteKey: String?) {
    guard request.rerankDirective == nil else { return (request, nil) }
    guard let queryText = request.queryText, !queryText.isEmpty else {
        return (request, nil)
    }

    for route in recallRoutes {
        // Preference first: an off route never runs its predicate.
        guard preferences[route.preferenceKey] == true else { continue }
        if route.predicate(queryText) {
            return (route.transform(request), route.preferenceKey)
        }
    }

    return (request, nil)
}
