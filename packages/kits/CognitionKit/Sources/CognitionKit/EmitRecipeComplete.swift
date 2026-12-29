// MARK: - Emit helpers

import Foundation
import IntellectusLib

/// Emit a recipe-complete event. The `stepCount` is the number of discrete
/// steps the recipe executed (e.g. recalled drawers, benchmarked plans).
/// When monitoring is disabled, zero cost.
///
/// - Parameters:
///   - name: The recipe's stable name string.
///   - stepCount: How many discrete items were processed (drawer count
///     for grounded synthesis; plan count for migration benchmark).
///   - ts: Caller-supplied epoch seconds.
@inline(__always)
func emitRecipeComplete(name: String, stepCount: Int, ts: Double) {
    // The step_count tag appears only on this complete event, not on "start".
    // The value is the step count as a Double so a dashboard can aggregate it.
    Intellectus.report(.metric(
        name: CognitionKitMetrics.recipeRun,
        value: Double(stepCount),
        tags: [
            "recipe": name,
            "status": "complete",
            "step_count": "\(stepCount)",
        ],
        ts: ts
    ))
}
