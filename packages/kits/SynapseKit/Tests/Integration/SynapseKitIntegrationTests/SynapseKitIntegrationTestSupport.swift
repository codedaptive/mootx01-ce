// SynapseKitIntegrationTestSupport.swift
//
// The setup family of this folder: fixtures and helpers shared by the integration suites, and no
// tests. This file holds the shadow mutation transaction's backend argument and fixture constants. The
// rest of the family is one `SynapseKitIntegrationTestSupport+<Area>.swift` file per area, plus one
// `<Suite>+Fixtures.swift` extension per suite that needs one:
//
// - Scratch directories (every suite that writes files): +ScratchDirectory and +ScratchTrait (the
// `.scratchDirectory` trait, `scratchURL` and `makeScratchStorage`). - Batch float resident lanes
// (BatchFloatResidentTests): +BatchFloat (`BatchFloatFixture`); the five batch float guard suites:
// +BatchFloatGuards (the float draws, unit vectors and `SecondWrite`) and one `+Fixtures` extension
// per suite. - Shadow mutation transaction (ShadowMutationTransactionIntegrationTests and
// WorkerDeferredWindowTests; RecoveryCandidateAdoptionHoldTests uses `Latch`): this file,
// +Synchronisation (`Cell`, `Latch` and `Hold`), +TappedRows, +TapStorage (`TapStorage` over
// `TappedRows`, counted by the `RowTap` in RowTap.swift) and +ShadowHelpers (`SplitMix64` and the
// input, engram and settle helpers). - Shared resident recovery
// (SharedResidentRecoveryIntegrationTests): +RecoveryFixtures (the staging cases, the recovery rows
// and windows), +Rig, the +RecoveryStorage and +ScriptedObserver decorators, +ChangeFeed, and
// +RecoveryCells (the install receipts, `RecoveryLatch`, named `Latch` inside that suite through the
// member alias in SharedResidentRecoveryIntegrationTests+Fixtures.swift, and `Slot`, also
// FlushPublicationTurnTests'). - Live PostgreSQL migration (VectorStorePostgreSQLLiveMigrationTests):
// the v5 declaration, the expected catalog, and the storage and catalog helpers, in
// VectorStorePostgreSQLLiveMigrationTests+Fixtures.swift.
//
// The scratch, shadow mutation and recovery fixtures are copies of the ones in the
// Tests/SynapseKitTests/SynapseKitTestSupport*.swift family and
// Tests/SynapseKitTests/TestScratchStorage.swift, trimmed to what this folder's cases reach: a test
// target cannot import another test target.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
@testable import SynapseKit

// MARK: - Shadow mutation transaction

/// The storage backends a root runs on.
enum ShadowMutationBackend: String, CaseIterable, Sendable {
    case sqlite
    case inMemory
}

enum Fixture {
    static let other = "smt-other"
    static let now = Date(timeIntervalSince1970: 1_700_000_000)

    /// A caller-owned table, standing in for CorpusKit's token rows.
    static let callerSchema = SchemaDeclaration(
        kitID: "ShadowMutationCaller",
        version: 1,
        tables: [
            TableDeclaration(
                name: "caller_tokens",
                columns: [.text("name", nullable: false), .int("value", nullable: false)],
                primaryKey: ["name"])
        ])
}
