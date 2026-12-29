// CommitNotificationConstantFixtures.swift
// CommitNotificationTests setup: the items schema and the R-256 and K-258 run sizes.

import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import PersistenceKitInMemory
import PersistenceKitTestSupport

extension CommitNotificationTests {

    static let schema = SchemaDeclaration(
        kitID: "CommitNotification",
        version: 1,
        tables: [TableDeclaration(name: "items",
            columns: [.uuid("id"), .text("val", nullable: true)],
            primaryKey: ["id"])])

    /// Changes per run in the R-256 cases: more than the 1,024 changes the Swift
    /// streams held before R-256 made them unbounded. Each case writes them all
    /// and reads only afterwards, so a stream that drops any change fails it.
    static let r256ChangeCount = 1_100

    /// Rounds for the written-right-after cases. Each round subscribes or writes
    /// afresh, so one run covers many interleavings; a missed change stops the
    /// run at once. On unfixed SQLite the latest first miss was round 5,636;
    /// 10,000 rounds exceed that while leaving room within the one-minute limit.
    static let k258Rounds = 10_000

    /// Rounds for the committed-before case. On unfixed SQLite the earlier row
    /// was delivered by round 82, so 2,000 rounds cover the observed misses
    /// while leaving room within the one-minute time limit.
    static let k258CommittedRounds = 2_000
}
