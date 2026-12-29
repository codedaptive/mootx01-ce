// CorpusProviderCountsStore+RestoreMisses.swift
// The restore-miss predicate shared by restore and the train-attempt check.

import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit

/// Store-level log: the format-version gate in `restoreCounts(into:)` reports
/// a refused counts blob here so an operator can see why a provider retrained
/// from the corpus instead of restoring its counts.
private let countsLog = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "CorpusKit")

extension CorpusProviderCountsStore {

    /// Whether a restore of this provider key would miss: exactly the cases in
    /// which `restoreCounts(into:modelID:modelVersion:)` returns false, decided
    /// by the same predicate before any decode, so the two cannot diverge.
    ///
    /// A miss is no counts row under the key, the empty invalidation sentinel,
    /// or a stored frame with the same magic and another version byte than
    /// `currentFrame`. Reads only; writes no marker.
    ///
    /// - Parameter currentFrame: the `serializeCounts()` header of an instance
    ///   reconstructed from the slot's factory (fresh) basis blob.
    func restoreMisses(
        modelID: String, modelVersion: String, currentFrame: Data
    ) async throws -> Bool {
        try await restorableCounts(
            modelID: modelID, modelVersion: modelVersion, currentFrame: currentFrame) == nil
    }

    /// Apply the restore-miss predicate to the caller's view without decoding provider bytes.
    func restoreMisses(
        modelID: String, modelVersion: String, currentFrame: Data, from rowStore: any RowStore
    ) async throws -> Bool {
        try await restorableCounts(
            modelID: modelID, modelVersion: modelVersion,
            currentFrame: currentFrame, from: rowStore) == nil
    }

    /// Whether a counts row exists under the key. A column-projected read: it
    /// never loads the `counts` column, so a status poll can ask it without
    /// paying for the blob. It does not detect the sentinel or a stale frame;
    /// `restoreMisses` does, on a train attempt.
    func hasCountsRow(modelID: String, modelVersion: String) async throws -> Bool {
        let rows = try await storage.rowStore.query(
            table: "corpus_provider_counts",
            where: .and([
                .eq(Column(table: "corpus_provider_counts", name: "model_id"), .text(modelID)),
                .eq(Column(table: "corpus_provider_counts", name: "model_version"), .text(modelVersion))
            ]),
            orderBy: [],
            limit: 1,
            offset: nil,
            columns: ["model_id"])
        return !rows.isEmpty
    }

    /// The stored counts row when a restore can use it, or nil on a restore
    /// miss. The single decision `restoreCounts` and `restoreMisses` share.
    private func restorableCounts(
        modelID: String, modelVersion: String, currentFrame: Data
    ) async throws -> PersistedCounts? {
        try await restorableCounts(
            modelID: modelID, modelVersion: modelVersion,
            currentFrame: currentFrame, from: storage.rowStore)
    }

    /// Share the sentinel and stale-frame gates across ordinary and caller-scoped reads.
    func restorableCounts(
        modelID: String, modelVersion: String, currentFrame: Data, from rowStore: any RowStore
    ) async throws -> PersistedCounts? {
        guard let persisted = try await load(modelID: modelID, modelVersion: modelVersion, from: rowStore) else {
            return nil
        }
        // Sentinel intercept: placed before the v4 branch of the restore because the
        // upgrade step does NOT delete the v4 term-dictionary or term-payload rows —
        // they can outlive the invalidated blob. Without this check the v4 branch
        // would pass an empty header to the provider's `expectMagic`, which throws
        // "truncated blob reading magic". A miss here lets the caller route to a
        // full corpus retrain as the migration intended.
        if Self.isInvalidatedCounts(persisted.counts) {
            return nil
        }
        // Format-version gate: a counts blob written by another codec generation
        // for this provider (same magic, other version byte) cannot be restored —
        // its layout is not the one the provider reads. Treat it exactly like the
        // sentinel: "no usable counts, rebuild from the corpus". The caller's
        // corpus-path retrain then re-persists counts in the current format.
        if BasisBlobFrame.isStaleVersion(persisted: persisted.counts, current: currentFrame) {
            countsLog.error(
                "counts for \(modelID, privacy: .public)@\(modelVersion, privacy: .public) are format v\(BasisBlobFrame.formatVersion(of: persisted.counts) ?? 0, privacy: .public); this build writes v\(BasisBlobFrame.formatVersion(of: currentFrame) ?? 0, privacy: .public). Treating as no counts; the corpus-path retrain rebuilds them.")
            return nil
        }
        return persisted
    }
}
