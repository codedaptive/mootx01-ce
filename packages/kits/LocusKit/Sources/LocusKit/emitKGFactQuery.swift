import Foundation
import IntellectusLib

/// Emit a KGFact-query metric.
///
/// Called at the end of `DrawerStore.kgFacts(forDrawerID:)` and
/// `DrawerStore.allKGFacts()`, after the result array is populated.
///
/// `locuskit.kgfact.query_result_count`: number of facts returned.
///
/// Tags: `estate`, `query` — "drawer" for the per-drawer path, "all" for
/// active estate-wide facts, "filtered" for equality-filtered facts, and
/// "timeline" for all estate-wide history.
///
/// - Parameters:
///   - resultCount: Number of KGFacts returned.
///   - estateTag: The estate UUID string.
///   - queryLabel: Short label: "drawer", "all", "filtered", or "timeline".
@inline(__always)
func emitKGFactQuery(resultCount: Int,
                     estateTag: String, queryLabel: String) {
    // Result count: how many facts the KG surface is returning per
    // recall; correlates with recall-graph density. The timestamp clock
    // is read only inside report's enabled-only autoclosure (S-93).
    Intellectus.report(.metric(
        name: "locuskit.kgfact.query_result_count",
        value: Double(resultCount),
        tags: ["estate": estateTag, "query": queryLabel],
        ts: Date().timeIntervalSince1970
    ))
}
