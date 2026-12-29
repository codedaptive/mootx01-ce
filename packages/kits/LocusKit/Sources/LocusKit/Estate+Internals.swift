import EngramLib
import Foundation
import IntellectusLib
import PersistenceKit
import SubstrateML
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

public extension Estate {
    // MARK: - Internals

    /// Internal Sendable peek used by tests to verify drawer state
    /// after a verb call. `DrawerStore` is not `Sendable`, so the
    /// store reference itself cannot exit the actor; the returned
    /// `Drawer?` is `Sendable` and crosses the boundary safely.
    /// Not part of the public API — declared `internal` so that
    /// `@testable import LocusKit` reaches it while production
    /// callers do not.
    internal func _peekDrawer(id: RowID) async throws -> Drawer? {
        try await store.getDrawer(id: id)
    }

    /// Update a drawer's provenance bitmap. Called by GeniusLocusKit's
    /// enrichment-status paths (`updateEnrichmentStatus`,
    /// `resolveEnrichmentProposal`), which move the enrichment-status field
    /// (bits 36-41, cookbook §2.5), for example from `qid_pending` to
    /// `qid_completed`. The write is audited atomically by
    /// `DrawerStore.mutateProvenance`.
    ///
    /// Determinism: `now` is the caller-supplied timestamp; never reads `Date()`
    /// internally per CLAUDE.md.
    ///
    /// - Parameters:
    ///   - rowID: the drawer whose provenance bitmap to update.
    ///   - newProvenance: the full new provenance bitmap (caller constructs it
    ///     from the current value via `BitField.writeField`).
    ///   - changedBy: audit provenance — the agent driving the update.
    ///   - reason: optional human-readable reason written into the audit row.
    ///   - now: deterministic write timestamp.
    /// - Throws: `LocusKitError.drawerNotFound` if the row is absent.
    func mutateProvenance(
        rowID: RowID,
        newProvenance: Int64,
        changedBy: String,
        reason: String? = nil,
        now: Date
    ) async throws {
        try await store.mutateProvenance(
            drawerId: rowID,
            newProvenance: newProvenance,
            changedBy: changedBy,
            reason: reason,
            now: now
        )
    }

    /// Test-only helper. Overwrites a drawer's `provenance` bitmap via
    /// `DrawerStore.mutateProvenance`, writing an audit row for the
    /// change. `CaptureFrame` carries the full provenance frame (sourceType,
    /// channel, sensitivity, confirmation, confidence); this backdoor is for
    /// tests that stage an arbitrary raw provenance value directly, without
    /// re-capturing, to exercise reserved-gap or multi-axis combinations. Internal so
    /// `@testable import LocusKit` reaches it; production callers do not.
    internal func _setProvenance(rowID: RowID, newProvenance: Int64) async throws {
        try await store.mutateProvenance(
            drawerId: rowID,
            newProvenance: newProvenance,
            changedBy: "test-helper",
            reason: "test-fixture",
            now: Date()
        )
    }

    /// Test-only helper. Overwrites a drawer's `adjectiveBitmap` via
    /// `DrawerStore.mutateAdjective`, writing an audit row. Lets tests
    /// stage trust / sensitivity combinations not exposed through
    /// `CaptureFrame`. Internal so `@testable import LocusKit` reaches
    /// it; production callers do not.
    internal func _setAdjective(rowID: RowID, newAdjective: Int64) async throws {
        try await store.mutateAdjective(
            drawerId: rowID,
            newAdjective: newAdjective,
            changedBy: "test-helper",
            reason: "test-fixture",
            now: Date()
        )
    }

    /// Test-only helper. Drives a validated state transition via
    /// `DrawerStore.mutateState`, writing one sealed audit row. Tests use
    /// this to stage the dream-maintenance states (`.decayed`, `.expired`)
    /// that no consumer-facing verb reaches — `decay`/`expire` are
    /// dreaming-daemon transitions, not `MutationKind` cases — so the
    /// revive verb can be exercised from every legal source state.
    /// Internal so `@testable import LocusKit` reaches it; production
    /// callers do not.
    internal func _mutateState(
        rowID: RowID, to: State, via: RowVerb, now: Date
    ) async throws {
        try await store.mutateState(
            drawerId: rowID,
            to: to,
            via: via,
            changedBy: "test-helper",
            reason: "test-fixture",
            now: now
        )
    }

    /// Test-only helper. Returns the count of sealed audit events for a
    /// row, so tests can assert that a verb appended exactly one. Internal
    /// so `@testable import LocusKit` reaches it; production callers do not.
    internal func _auditEventCount(rowID: RowID) async throws -> Int {
        guard let uuid = UUID(uuidString: rowID) else { return 0 }
        return try await store.auditEventCountForRow(uuid)
    }

    /// The default wing for `capture` when `CaptureFrame.wing` is nil.
    /// `capture` reads `frame.wing` and falls back to this value when
    /// the caller does not supply an explicit wing.
    ///
    /// Captures without an explicit wing are filed under `defaultWingName` ("Agentic Memory"),
    /// regardless of estate owner, giving the AI a stable home wing across every estate.
    ///
    /// Non-throwing: the name is a compile-time constant; no manifest read needed.
    internal func defaultWing() -> String {
        return defaultWingName  // "Agentic Memory"
    }
}
