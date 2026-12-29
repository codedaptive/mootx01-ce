import CorpusKit

/// One entry in the recall route list: a preference key, a predicate over the
/// question text, and a transform over the request.
///
/// The router is a pure function over the request. It never reads the estate:
/// the director resolves every route's preference (one manifest read per
/// route, `"off"` → false, anything else or absent → true) and hands the
/// resolved map to `applyRecallRoutes(_:preferences:)`.
struct RecallRoute: Sendable {
    /// Estate-manifest key that turns this route on or off. Also the value
    /// reported in `GLKRecallResult.route` when the route fires, so the key
    /// read and the key reported are one string by construction.
    let preferenceKey: String
    /// True when the question's text should take this route.
    let predicate: @Sendable (String) -> Bool
    /// The request as it leaves the router when this route fires.
    let transform: @Sendable (GLKRecallRequest) -> GLKRecallRequest
}
