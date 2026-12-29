// CognitionKitTelemetry.swift
//
// Self-report telemetry constants for CognitionKit; the emit helpers are in
// EmitRecipeStart.swift and EmitRecipeComplete.swift.
// Every emit site uses the metric names declared here.
//
// IntellectusLib contract (off by default):
//   Intellectus.report(...) is a single atomic load + branch when
//   monitoring is disabled. Zero allocation, no clock, no lock.
//   The autoclosure argument is never evaluated when disabled.
//   Results are byte-identical regardless of monitoring state (C-Det).
//
// Metric inventory:
//
//   cognitionkit.recipe.run
//     Emitted twice per recipe invocation: once at entry ("start")
//     and once at success exit ("complete"). Tags:
//       recipe    — the recipe's stable name string
//       status    — "start" | "complete"
//       step_count — (complete only) total steps executed
//     Value: 1.0 on start, Double(stepCount) on complete.
//
// Callers: GroundedSynthesis.run, MigrationBenchmark.run.
// The ts argument is always caller-supplied epoch seconds. No clock is
// read inside the module, so the determinism contract holds.

import Foundation
import IntellectusLib

// MARK: - Metric name constants

/// Stable metric names emitted by CognitionKit.
public enum CognitionKitMetrics {
    /// Emitted at recipe entry (status "start") and exit (status "complete").
    /// Follows the NeuronKit telemetry naming pattern (e.g. `neuronkit.dream.cycle`).
    public static let recipeRun = "cognitionkit.recipe.run"
}
