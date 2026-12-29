// ContentCountsPayload.swift
//
// Codable payload for the moot-mgr loopback HTTP read-API (MOOT_MGR_SPEC §13, Routes).
// Metadata only: no rung/memory content is projected onto a read payload.

import Foundation

// MARK: - ContentCountsPayload (nested in EstatePayload)

/// Content-type breakdown for one estate — counts of each noun shape currently
/// stored in the estate's substrate.
///
/// No payload builder populates this, so `EstatePayload.contentCounts` is
/// nil on every response. When populated, it is nil for
/// externally-observed estates (observer-only host) and for estates the admin
/// plane has not materialised. The Resources tab renders these as per-estate
/// rows; nil fields show "n/a".
public struct ContentCountsPayload: Codable, Sendable, Equatable {
    /// Number of Wing nodes in the estate's spatial tree.
    public let wingCount: Int
    /// Number of Drawer (noun type 0) rows.
    public let drawerCount: Int
    /// Number of KGFact (noun type 2) rows.
    public let kgFactCount: Int
    /// Number of DiaryEntry (noun type 3) rows.
    public let diaryEntryCount: Int
    /// Number of Proposal (noun type 4) rows.
    public let proposalCount: Int

    public init(
        wingCount: Int,
        drawerCount: Int,
        kgFactCount: Int,
        diaryEntryCount: Int,
        proposalCount: Int
    ) {
        self.wingCount = wingCount
        self.drawerCount = drawerCount
        self.kgFactCount = kgFactCount
        self.diaryEntryCount = diaryEntryCount
        self.proposalCount = proposalCount
    }
}
