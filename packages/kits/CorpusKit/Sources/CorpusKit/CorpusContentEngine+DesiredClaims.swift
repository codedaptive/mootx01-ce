// CorpusContentEngine+DesiredClaims.swift
//
// The engine's representation claims: registering the desired claim set
// (`registerClaims`, `registerDesiredClaims`), reading it (`currentDesiredClaims`),
// the one claims rule (`desiredClaims(slots:attached:existing:hasCoverageRow:)`,
// CORPUSKIT_SPEC I-21; the Swift twin of Rust `desired_claim_keys`) and its
// per-engine form (`desiredClaims(existing:)`) with its coverage probe. Reconcile
// (`reconcileConfiguredProviders`) is in CorpusContentEngine+ReconcileProviders.swift.
//
// Tests: Tests/CorpusKitTests/RecallTombstoneFilterTests.swift and
// Tests/CorpusKitWholeRecordDenseTests/FloatLaneTombstoneFilterTests.swift call
// `registerClaims`.

import Foundation
import PersistenceKit
import SynapseKit

extension CorpusContentEngine {
    /// Register this engine's desired representation claims (`desiredClaims`;
    /// idempotent). It registers every desired key, held ones included, so each call
    /// refreshes their `claimed_at`, and releases nothing. Exposed so lifecycle paths
    /// can pre-claim at construction.
    public func registerClaims(now: Date) async throws {
        _ = try await registerDesiredClaims(now: now)
    }

    /// The writers' registration step: reads the held claims once, registers every
    /// key of the desired set at `now`, releases nothing, and returns the set, which
    /// the writer then uses to decide which slots get a float row.
    func registerDesiredClaims(now: Date) async throws -> Set<VectorRepresentationKey> {
        let desired = try await currentDesiredClaims()
        for key in desired.sorted() {
            try await claims.registerClaim(consumer: Self.claimsConsumer, key: key, now: now)
        }
        return desired
    }

    /// The desired claim set for the held claims, read-only: it registers nothing.
    /// `recomposeDenseVector` uses it to decide which slots get a float row.
    package func currentDesiredClaims() async throws -> Set<VectorRepresentationKey> {
        try await desiredClaims(
            existing: Set(claims.claims(consumer: Self.claimsConsumer)))
    }

    /// The one claims rule (CORPUSKIT_SPEC I-21), for `slots` in slot order: lane 0 for
    /// the default slot (index 0) and, unless `attached`, for every slot, since attached
    /// mode writes binary rows for the default slot only (GLK's Hamming readers all
    /// probe the default model); lane 1 for a slot whose lane-1 key is in `existing`,
    /// else for a slot whose model has no coverage row (`hasCoverageRow`). A held lane-1
    /// key is kept without a probe. It runs on its caller's actor, so the engine
    /// can pass a probe that calls back into itself.
    nonisolated(nonsending) static func desiredClaims(
        slots: [(modelID: String, modelVersion: String)],
        attached: Bool,
        existing: Set<VectorRepresentationKey>,
        hasCoverageRow: (String) async throws -> Bool
    ) async rethrows -> Set<VectorRepresentationKey> {
        var desired: Set<VectorRepresentationKey> = []
        for (index, slot) in slots.enumerated() {
            if index == 0 || !attached {
                desired.insert(VectorRepresentationKey(
                    modelID: slot.modelID, modelVersion: slot.modelVersion, vectorIndex: 0))
            }
            let lane1 = VectorRepresentationKey(
                modelID: slot.modelID, modelVersion: slot.modelVersion, vectorIndex: 1)
            if existing.contains(lane1) {
                desired.insert(lane1)
            } else if try await !hasCoverageRow(slot.modelID) {
                desired.insert(lane1)
            }
        }
        return desired
    }

    /// The claims rule (`desiredClaims(slots:attached:existing:hasCoverageRow:)`) for
    /// this engine's slots and mode, probing this engine's coverage table.
    func desiredClaims(
        existing: Set<VectorRepresentationKey>
    ) async throws -> Set<VectorRepresentationKey> {
        try await Self.desiredClaims(
            slots: slots.map { ($0.provider.modelID, $0.provider.modelVersion) },
            attached: configuration.mode == .attached,
            existing: existing,
            hasCoverageRow: { try await self.hasCoverageRow(modelID: $0) })
    }

    /// Whether any coverage row names `modelID`: a limit-1 probe, never a count,
    /// because the table's key is (content_id, model_id) and a count scans it.
    private func hasCoverageRow(modelID: String) async throws -> Bool {
        let rows = try await storage.rowStore.query(
            table: "corpus_provider_coverage",
            where: .eq(Column(table: "corpus_provider_coverage", name: "model_id"), .text(modelID)),
            orderBy: [], limit: 1, offset: nil, columns: ["model_id"])
        return !rows.isEmpty
    }
}
