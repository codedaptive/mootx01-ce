// SynapseKitTestSupport.swift
//
// The setup family of this folder: fixtures and helpers shared by the split
// suites, and no tests. This file holds the shadow mutation transaction's
// arguments, fixture constants and injected errors. The rest of the family is
// one `SynapseKitTestSupport+<Area>.swift` file per area, among them:
//
// - Shadow mutation transaction (ShadowMutationTransactionTests+*.swift):
//   +Synchronisation (`Cell`, `Latch`, `Hold`), +RowTap, +TappedRows (with
//   `HeldObserver`), +TapStorage (with the value-type `ValueStorage`),
//   +ShadowHelpers, +ShadowReaders (registry, vector, graph and token readers)
//   and +ParticipantActions.
// - Shared resident recovery (SharedResidentRecoveryTests+*.swift):
//   +RecoveryCases, +RecoveryFixtures, +FloatLane, +Rig, +RecoveryStorage,
//   +ScriptedObserver, +ChangeFeed and +RecoveryCells. Its one-way signal is
//   `RecoveryLatch`; the suite names it `Latch` through a member alias
//   (SharedResidentRecoveryTests+Fixtures.swift), beside the shadow suite's
//   own `Latch`.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

// MARK: - Shadow mutation transaction

// MARK: - Arguments

/// The storage backends every root runs on unless it says otherwise.
enum ShadowMutationBackend: String, CaseIterable, Sendable {
    case sqlite
    case inMemory
}

/// The session participants, for the per-participant roots.
enum ShadowMutationParticipant: String, CaseIterable, Sendable {
    case begin
    case publishRegistry
    case clearOwned
    case abandon
    case payloads
    case claimRegister
    case claimRelease
}

// MARK: - Fixture

enum Fixture {
    static let model = "smt-model"
    static let other = "smt-other"
    static let now = Date(timeIntervalSince1970: 1_700_000_000)
    static let floatBytes: Int64 = 32
    static let key = VectorRepresentationKey(modelID: "smt-claim-model", modelVersion: "1", vectorIndex: 0)

    static let busy = "vector store is inside a shadow mutation transaction"
    static let refused = "shadow mutation transaction rolled back: a session operation was refused"
    static let outstanding =
        "shadow mutation transaction rolled back: a session operation was still running when the body returned"
    static let valueType = "shadow mutation transaction needs a reference-type Storage"
    static func tableRefusal(_ table: String) -> String {
        "write to SynapseKit table \(table) outside a participant"
    }

    static let ownedTables = ["vectors", "vector_generations", "hnsw_graph", "vector_rep_claims"]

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

struct StaleToken: Error, Equatable {
    let expected: Int64
    let found: Int64
}

struct InjectedBeforeAdvance: Error, Equatable {}
struct BodyAbort: Error, Equatable {}
struct InjectedCommitFailure: Error {}
