import Foundation
import IntellectusLib

// MARK: - KGFact telemetry

/// Emit a KGFact-add metric.
///
/// Called at the end of `DrawerStore.addKGFact`, after the insert completes.
///
/// `locuskit.kgfact.add_count`: one unit per successful KGFact insertion.
///
/// Tags: `estate`.
///
/// - Parameters:
///   - now: The inserted KGFact's `filedAt` in epoch seconds (S-92).
///   - estateTag: The estate UUID string.
@inline(__always)
func emitKGFactAdd(now: Double, estateTag: String) {
    // Count: tracks knowledge-graph growth rate per estate.
    Intellectus.report(.metric(
        name: "locuskit.kgfact.add_count",
        value: 1.0,
        tags: ["estate": estateTag],
        ts: now
    ))
}
