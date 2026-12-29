// CorpusProviderCountsStore+Restore.swift
// Restores a provider's counts from term rows or the legacy blob.

import Foundation
import PersistenceKit

extension CorpusProviderCountsStore {

    /// Restore `provider`'s maintained counts, preferring term rows and
    /// falling back to the legacy single blob.
    ///
    /// The preference order is, in sequence:
    ///   1. Migration invalidation sentinel — returns false immediately.
    ///   2. v4 integer-keyed term rows — the current layout for new writes.
    ///   3. v3 term rows — upgraded estates not yet re-persisted in v4.
    ///   4. Legacy single blob — estates predating the term table.
    ///
    /// The fallback chain reads retained term rows or a whole blob when no
    /// v4 term rows are present. Current persists write v4 term rows when the
    /// provider decomposes counts, or a whole blob when it does not.
    ///
    /// A non-empty but undecodable blob still throws — real corruption must
    /// fail loudly rather than converting to a silent sentinel.
    ///
    /// - Returns: `false` on a restore miss (see `restoreMisses`): no row exists
    ///   for this provider key (start from zero), the stored row carries the
    ///   migration invalidation sentinel (rebuild from scratch is required), or
    ///   the stored counts frame is another codec version than `provider`
    ///   writes. Returns `true` when counts were successfully restored into
    ///   `provider`.
    @discardableResult
    public func restoreCounts(
        into provider: any TrainableEmbeddingBasis,
        modelID: String,
        modelVersion: String
    ) async throws -> Bool {
        try await restoreCounts(
            into: provider, modelID: modelID, modelVersion: modelVersion, from: storage.rowStore)
    }

    /// Restore through one caller-owned view, including the header and every fallback layout.
    @discardableResult
    func restoreCounts(
        into provider: any TrainableEmbeddingBasis,
        modelID: String,
        modelVersion: String,
        from rowStore: any RowStore
    ) async throws -> Bool {
        // `provider` is a freshly constructed instance by contract (every caller
        // reconstructs one from the empty factory blob before restoring into it),
        // so its `serializeCounts()` is the small header-only frame the stale
        // version check compares against.
        guard let persisted = try await restorableCounts(
            modelID: modelID, modelVersion: modelVersion,
            currentFrame: provider.serializeCounts(), from: rowStore)
        else { return false }
        // Preference order: v4 integer-keyed pair → v3 term rows → legacy
        // blob. Each earlier layout being empty means "not written in that
        // layout yet", never "empty vocabulary" — the fallbacks are what let
        // an un-upgraded estate keep working untouched.
        let v4Terms = try await loadTermPayloads(modelID: modelID, from: rowStore)
        if !v4Terms.isEmpty {
            try provider.restoreCounts(header: persisted.counts, terms: v4Terms)
            return true
        }
        let terms = try await loadVocab(modelID: modelID, modelVersion: modelVersion, from: rowStore)
        if terms.isEmpty {
            // Legacy layout, or a provider that does not decompose.
            try provider.restoreCounts(from: persisted.counts)
        } else {
            try provider.restoreCounts(header: persisted.counts, terms: terms)
        }
        return true
    }
}
