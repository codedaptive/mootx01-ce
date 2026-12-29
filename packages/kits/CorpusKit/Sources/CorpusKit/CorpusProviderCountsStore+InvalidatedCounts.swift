// CorpusProviderCountsStore+InvalidatedCounts.swift
// The migration invalidation sentinel and its predicate.

import Foundation

extension CorpusProviderCountsStore {

    // MARK: - Migration invalidation sentinel

    /// An empty `Data` blob written into `corpus_provider_counts.counts` by the
    /// upgrade step to signal "this provider's counts have been invalidated and
    /// must be rebuilt from the full corpus".
    ///
    /// The upgrade step cannot synthesise a per-provider counts header from scratch
    /// (it would need to know the exact provider format and current vocabulary),
    /// and it cannot delete the row because the companion `doc_count` / `vocab_size`
    /// columns are the durable growth-trigger anchors that the governor reads
    /// without deserialising the blob. Leaving those anchors in place lets the
    /// governor continue to observe estate size even during the rebuild window.
    ///
    /// An empty blob is the right signal because no valid serialised counts blob is
    /// ever empty — every format starts with a magic header. That makes the
    /// empty-blob sentinel unambiguous and keeps the scope narrow: a non-empty but
    /// undecodable blob must still throw (real corruption, not a sentinel), so the
    /// predicate cannot widen to "any undecodable blob". Writer and reader share
    /// the same predicate through `isInvalidatedCounts` so they cannot drift.
    public static let invalidatedCountsSentinel: Data = Data()

    /// Returns true when `bytes` carries the migration invalidation sentinel.
    ///
    /// Call this — never inline the `isEmpty` check — so writer and reader share
    /// one definition and cannot drift apart independently.
    public static func isInvalidatedCounts(_ bytes: Data) -> Bool { bytes.isEmpty }
}
