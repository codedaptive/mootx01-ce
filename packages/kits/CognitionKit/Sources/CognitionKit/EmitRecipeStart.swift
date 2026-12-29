// MARK: - Emit helpers

import Foundation
import IntellectusLib

/// Emit a recipe-start event. The `ts` is caller-supplied epoch seconds;
/// never call a clock here. When monitoring is disabled, zero cost.
///
/// - Parameters:
///   - name: The recipe's stable name string (e.g. "grounded_synthesis").
///   - ts: The caller's `now` in epoch seconds
///     (`now.timeIntervalSince1970`), computed once at the call site,
///     outside the autoclosure.
@inline(__always)
func emitRecipeStart(name: String, ts: Double) {
    // The autoclosure keeps the sample from being built while monitoring is off.
    Intellectus.report(.metric(
        name: CognitionKitMetrics.recipeRun,
        value: 1.0,
        tags: ["recipe": name, "status": "start"],
        ts: ts
    ))
}
