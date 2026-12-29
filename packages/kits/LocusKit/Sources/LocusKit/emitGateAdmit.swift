import Foundation
import IntellectusLib

// MARK: - Write-gate telemetry

/// Emit a write-gate ADMIT event (the write passed validation).
///
/// Called from `DrawerStore.gatedCaptureBody` after AuditGate.admit succeeds.
///
/// `locuskit.gate.admit_count`: value 1.0 per admitted write.
///
/// Tags: `estate`.
///
/// - Parameters:
///   - now: Epoch seconds at the gate decision point.
///   - estateTag: The estate UUID string.
@inline(__always)
func emitGateAdmit(now: Double, estateTag: String) {
    // Count: one unit per write that passed AuditGate.admit validation.
    // Correlates with successful capture volume for the estate.
    Intellectus.report(.metric(
        name: "locuskit.gate.admit_count",
        value: 1.0,
        tags: ["estate": estateTag],
        ts: now
    ))
}
