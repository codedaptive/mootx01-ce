// CorpusProviderCountsStore+ReferenceExt.swift
//
// The `ext` bytes `upsertReference` writes for a counts reference row.

import Foundation

extension CorpusProviderCountsStore {

    /// The `ext` bytes a reference row persists: the subsumed marker when the
    /// subsumed bit is set (its growth terms are not written), else the growth
    /// terms, or nil (stored NULL) when there are none.
    static func referenceExt(for row: PersistedCountsReference) -> Data? {
        row.isSubsumed ? subsumedReferenceExt : growthReferenceExt(row.growthTermDigests)
    }
}
