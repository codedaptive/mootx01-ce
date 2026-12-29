// EstateMaintenanceSink.swift
//
// Production adapter that binds `MaintenanceProposalSink` to a live
// GeniusLocusKit estate (NEURONKIT_SPEC § 5 B-1).
//
// ── Why this lives in NeuronKit, not GeniusLocusKit ──────────────────────
// `MaintenanceProposalSink` is declared in NeuronKit, and GLK sits below NK
// in the stack, so GLK cannot import NK without a circular package
// dependency. NeuronKit is the only package that sees both the protocol and
// the GLK estate surface — the same constraint that placed
// `EstateDreamingSink` here.
//
// ── Write path ────────────────────────────────────────────────────────────
// Every write goes through the GLK verb surface, the only legal write path
// (B-1). `propose(_:now:)` sends a drawer-targeted frame to
// `GeniusLocusKit.propose(_:_:now:)` and a system-state frame (by-reference drift,
// audit integrity: `ProposeFrame.isMaintenanceSystemState`) to
// `GeniusLocusKit.proposeSystemState(_:_:now:)`, which looks up no drawer.
// Both stamp the proposal at the caller's `now`.
// `recordCycleDiary(_:now:)` goes to `GeniusLocusKit.addDiaryEntry(in:_:now:)`
// with the caller's cycle instant; GLK substitutes "no-embedding" for an
// empty `embeddingModelID` so the daemon's text-only diary entries pass the
// storage layer's model-ID constraint.

import Foundation
import GeniusLocusKit
import SubstrateTypes

/// Production adapter that binds `MaintenanceProposalSink` to a live estate.
/// With `EstateMaintenanceReader`, it lets the maintenance daemon write real
/// `Proposal` and `DiaryEntry` rows through a live estate.
public struct EstateMaintenanceSink: MaintenanceProposalSink {

    /// Emits one drawer-targeted proposal on the estate's `propose` verb,
    /// stamped at the `Date`.
    private let proposeFrame: @Sendable (ProposeFrame, Date) async throws -> Void
    /// Files one system-state proposal on the estate, stamped at the `Date`.
    private let proposeSystemState: @Sendable (SystemStateProposeFrame, Date) async throws -> Void
    /// Files one diary entry on the estate; the row is stored with the entry's
    /// `filedAt`. The `Date` is the caller's instant, passed to GLK
    /// `addDiaryEntry(in:_:now:)`, which seeds the estate clock only on the
    /// call that builds the handle's diary store; a cached store ignores it.
    private let addDiaryEntry: @Sendable (DiaryEntry, Date) async throws -> Void
    /// Rewrites one drawer's provenance bitmap and appends its audit row:
    /// `(rowID, newProvenance, changedBy, now)`.
    private let mutateEnrichmentStatus: @Sendable (RowID, Int64, String, Date) async throws -> Void

    /// Construct a sink over the addressed estate.
    ///
    /// - Parameters:
    ///   - handle: the estate to write to.
    ///   - kit: the GeniusLocusKit actor that owns the estate registry.
    public init(handle: EstateHandle, kit: GeniusLocusKit) {
        self.init(
            propose: { frame, now in _ = try await kit.propose(handle, frame, now: now) },
            proposeSystemState: { frame, now in
                _ = try await kit.proposeSystemState(handle, frame, now: now)
            },
            addDiaryEntry: { entry, now in try await kit.addDiaryEntry(in: handle, entry, now: now) },
            updateEnrichmentStatus: { rowID, newProvenance, changedBy, now in
                try await kit.updateEnrichmentStatus(
                    in: handle,
                    rowID: rowID,
                    newProvenance: newProvenance,
                    changedBy: changedBy,
                    now: now)
            })
    }

    /// Construct a sink over the given estate writes. The public
    /// `init(handle:kit:)` binds them to `GeniusLocusKit.propose(_:_:now:)`,
    /// `proposeSystemState(_:_:now:)`, `addDiaryEntry(in:_:now:)` and
    /// `updateEnrichmentStatus(in:rowID:…)`; tests pass fakes so the sink runs
    /// with no estate.
    ///
    /// - Parameters:
    ///   - propose: emits one proposal at the `Date`; the stored `Proposal` is
    ///     not returned.
    ///   - proposeSystemState: files one system-state proposal at the `Date`;
    ///     the stored `Proposal` is not returned.
    ///   - addDiaryEntry: files one diary entry, stored with its `filedAt`;
    ///     the `Date` (the caller's instant) seeds the estate clock only on the
    ///     call that builds the handle's diary store; a cached store ignores it.
    ///   - updateEnrichmentStatus: rewrites one drawer's provenance as
    ///     `(rowID, newProvenance, changedBy, now)`.
    init(
        propose: @escaping @Sendable (ProposeFrame, Date) async throws -> Void,
        proposeSystemState: @escaping @Sendable (SystemStateProposeFrame, Date) async throws -> Void,
        addDiaryEntry: @escaping @Sendable (DiaryEntry, Date) async throws -> Void,
        updateEnrichmentStatus: @escaping @Sendable (RowID, Int64, String, Date) async throws -> Void
    ) {
        self.proposeFrame = propose
        self.proposeSystemState = proposeSystemState
        self.addDiaryEntry = addDiaryEntry
        self.mutateEnrichmentStatus = updateEnrichmentStatus
    }

    // MARK: - MaintenanceProposalSink

    /// Emit a remediation proposal (NEURONKIT_SPEC § 5 B-2).
    ///
    /// A system-state frame (`frame.isMaintenanceSystemState`) is filed with
    /// `GeniusLocusKit.proposeSystemState` under the id
    /// `maintenance-<now in epoch millis>-<target>`, filed at `now`. Any other
    /// frame goes to `GeniusLocusKit.propose(_:_:now:)`, which maps its kind via
    /// `mapBrainKindToSubstrate` and dispatches to `Estate.propose`, filed at
    /// `now`. The stored `Proposal` is discarded; the daemon only needs the
    /// write to succeed.
    public func propose(_ frame: ProposeFrame, now: Date) async throws {
        guard frame.isMaintenanceSystemState else {
            try await proposeFrame(frame, now)
            return
        }
        try await proposeSystemState(
            SystemStateProposeFrame(
                id: "maintenance-\(EpochMillis.from(now))-\(frame.target)",
                target: frame.target,
                kind: frame.kind,
                justification: frame.justification),
            now)
    }

    /// Record exactly one diary entry summarising the cycle (NEURONKIT_SPEC § 5 B-4a),
    /// through `GeniusLocusKit.addDiaryEntry(in:_:now:)` with the caller's
    /// cycle `now`. Maintenance diary entries carry no embedding;
    /// `addDiaryEntry` fills the model id.
    public func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws {
        try await addDiaryEntry(entry, now)
    }

    /// Update a drawer's provenance bitmap after a QID-pending retry
    /// (NEURONKIT_SPEC § 5 B-4a), through
    /// `GeniusLocusKit.updateEnrichmentStatus(in:rowID:…)`, which calls
    /// `Estate.mutateProvenance` and appends an audit row atomically. The
    /// caller sets the enrichment-status field (bits 36-41) of
    /// `newProvenance` to the retry outcome.
    public func updateEnrichmentStatus(
        rowID: RowID,
        newProvenance: Int64,
        now: Date
    ) async throws {
        try await mutateEnrichmentStatus(
            rowID,
            newProvenance,
            // The daemon's stable agent name, the same name the cycle diary
            // entries are filed under, so the audit row traces to it.
            "maintenance-daemon",
            now
        )
    }
}
