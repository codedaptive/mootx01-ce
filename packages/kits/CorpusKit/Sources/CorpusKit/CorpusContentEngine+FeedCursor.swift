// CorpusContentEngine+FeedCursor.swift
// The applied feed cursor and the indexed content IDs.
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import SynapseKit
import Synchronization

extension CorpusContentEngine {
    func advanceFeedCursor(_ cursor: String, now: Date) async throws {
        try await indexState.advance(CorpusIndexState(
            contentID: Self.feedCursorRowID, revision: 0, digest: "",
            indexVersion: Self.indexVersion, appliedCursor: cursor, updatedAt: now,
            operationalBitmap: feedCursorBitmap))
    }

    /// The last applied feed cursor, or nil when no feed change has been
    /// applied yet.
    public func appliedFeedCursor() async throws -> String? {
        try await indexState.state(for: Self.feedCursorRowID)?.appliedCursor
    }

    /// Active indexed content IDs — content that is lexically indexed and
    /// not removed. Excludes the feedCursorRowID sentinel (which carries
    /// `lexically_indexed=0`) and any soft-deleted rows. This is the
    /// active-content set used for backfill, batch-train, and reconciliation.
    public func indexedContentIDs() async throws -> [CorpusContentID] {
        // activeIndexedStates() filters: isLexicallyIndexed && !isRemoved.
        // The feedCursorRowID sentinel carries operationalBitmap=0 so
        // isLexicallyIndexed=false — it is already excluded.
        try await indexState.activeIndexedStates().map(\.contentID)
    }
}
