// AriaV2DiagnosticsDispatchCoverageTests+MigrationConfirm.swift: moot_migration_confirm dispatch:
// decode refusals, won and disqualified branches, discard-only confirms, unknown ids.

import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
import Testing
@testable import AriaMCP

extension AriaV2DiagnosticsDispatchCoverageTests {

    // MARK: - moot_migration_confirm

    /// V-d (dispatch): a confirm that names neither a winner nor a discard id is
    /// refused at decode with -32602 before the orchestration provider is reached.
    /// `{}` and `{discard_branch_ids: []}` both take that path. The fault names the
    /// discard argument because that is the argument the caller left empty.
    @Test("moot_migration_confirm refuses a call with neither winner nor discard ids at $.discard_branch_ids")
    func migrationConfirmDispatchRefusesEmptyCall() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        let shapes: [JSONValue] = [
            .object([:]),
            .object(["discard_branch_ids": .array([])]),
        ]
        for shape in shapes {
            do {
                _ = try await dispatcher.dispatch(name: "moot_migration_confirm", arguments: shape)
                Issue.record("moot_migration_confirm with \(shape) must throw JSONRPCError invalidParams")
            } catch let error as JSONRPCError {
                #expect(error.code == JSONRPCErrorCode.invalidParams, "got code: \(error.code)")
                #expect(
                    error.message == "Argument 'discard_branch_ids' must be a non-empty array of UUIDs when 'winner_branch_id' is omitted.",
                    "got message: \(error.message)")
                #expect(
                    error.data?.objectValue?["path"] == .string("$.discard_branch_ids"),
                    "got data: \(String(describing: error.data))")
            }
        }
    }

    /// V-a (dispatch): a by-id confirm that names a Won branch among its discard
    /// ids is refused with CognitionKit's action text verbatim, not the fixed
    /// operational message. The refusal is not retryable, because the same call
    /// cannot succeed. Nothing moves: the new winner stays active and the branch
    /// that already won stays won.
    @Test("moot_migration_confirm names a won loser with its action text and is not retryable")
    func migrationConfirmWonLoserRefusalCarriesActionText() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let firstRun = try await runMigration(
            dispatcher, tag: "won", entries: cleanEntries("won"), latticeCodes: ["000", "100"])
        let wonLoser = try #require(firstRun["winner_branch_id"]?.stringValue)
        let setup = try await confirm(dispatcher, winner: wonLoser, discard: [])
        #expect(setup.objectValue?["isError"] == .bool(false), "the first promotion must succeed; got: \(setup)")

        let secondRun = try await runMigration(
            dispatcher, tag: "live", entries: cleanEntries("live"), latticeCodes: ["000", "100"])
        let winner = try #require(secondRun["winner_branch_id"]?.stringValue)
        let result = try await confirm(dispatcher, winner: winner, discard: [wonLoser])

        #expect(result.objectValue?["isError"] == .bool(true))
        let error = try #require(
            result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(error["code"] == .string("orchestration_unavailable"), "got: \(error)")
        #expect(
            error["message"] == .string("discard branch \(wonLoser) in terminal status won"),
            "got: \(error)")
        #expect(error["retryable"] == .bool(false), "got: \(error)")

        let winnerID = try #require(UUID(uuidString: winner))
        let wonID = try #require(UUID(uuidString: wonLoser))
        let winnerLookup = await kit.branchHandle(for: winnerID)
        let wonLookup = await kit.branchHandle(for: wonID)
        let winnerBranch = try #require(winnerLookup)
        let wonBranch = try #require(wonLookup)
        #expect(winnerBranch.status == .active, "a refused confirm must not promote the winner")
        #expect(wonBranch.status == .won, "a refused confirm must not change the won loser")
    }

    /// Gate (a), winner side: a by-id confirm whose winner already won is refused
    /// with the fixed, retryable `orchestration_unavailable` envelope, and no
    /// branch changes: the won branch stays won and the named loser stays active.
    @Test("moot_migration_confirm naming a won winner changes nothing and is refused")
    func migrationConfirmWonWinnerChangesNothing() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let run = try await runMigration(
            dispatcher, tag: "wonwin", entries: cleanEntries("wonwin"), latticeCodes: ["000", "100"])
        let won = try #require(run["winner_branch_id"]?.stringValue)
        let setup = try await confirm(dispatcher, winner: won, discard: [])
        #expect(setup.objectValue?["isError"] == .bool(false), "the first promotion must succeed; got: \(setup)")

        let loser = try await NeuronKit.deriveBranch(name: "wonwin loser", from: handle, in: kit, now: fixtureCaptureInstant)
        let result = try await confirm(
            dispatcher, winner: won, discard: [loser.branchID.uuidString.lowercased()])
        try expectOrchestrationUnavailable(result, tool: "moot_migration_confirm")

        let wonID = try #require(UUID(uuidString: won))
        let wonLookup = await kit.branchHandle(for: wonID)
        let loserLookup = await kit.branchHandle(for: loser.branchID)
        let wonBranch = try #require(wonLookup)
        let loserBranch = try #require(loserLookup)
        #expect(wonBranch.status == .won, "a refused confirm must leave the won branch won")
        #expect(loserBranch.status == .active, "a refused confirm must not discard the named loser")
    }

    /// V-b (dispatch): a run with no winner (every plan disqualified) is cleaned
    /// up by a discard-only confirm. The reply is `discarded`, carries no
    /// `promoted_branch_id` or `discarded_branch_ids`, lists outcome IDs in sorted
    /// order, and marks every branch discarded. Repeating the call reports `already_discarded` for each.
    @Test("discard-only confirm discards every disqualified branch and reports already_discarded on repeat")
    func migrationConfirmDiscardOnlyDiscardsDisqualified() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let run = try await runMigration(
            dispatcher, tag: "blank", entries: [(id: "blank-a", content: "")],
            latticeCodes: ["000", "100"])
        #expect(run["winner_branch_id"] == nil, "a run whose every plan is disqualified names no winner")
        let ids = disqualifiedIDs(run)
        #expect(ids.count == 2, "both plans must be disqualified; got: \(ids)")

        let first = try await confirm(dispatcher, winner: nil, discard: ids)
        #expect(first.objectValue?["isError"] == .bool(false), "got: \(first)")
        let firstData = try #require(data(first), "discard-only confirm must return data; got: \(first)")
        #expect(firstData["status"] == .string("discarded"))
        #expect(firstData["promoted_branch_id"] == nil, "a discard-only reply names no promoted branch")
        #expect(firstData["discarded_branch_ids"] == nil)
        #expect(outcomeIDs(firstData) == sortedLowercase(ids))
        #expect(outcomeStatuses(firstData) == Array(repeating: "discarded", count: ids.count))
        for id in ids {
            let branchID = try #require(UUID(uuidString: id))
            let lookup = await kit.branchHandle(for: branchID)
            let branch = try #require(lookup)
            #expect(branch.status == .discarded, "branch \(id) must read discarded")
        }

        let second = try await confirm(dispatcher, winner: nil, discard: ids)
        #expect(second.objectValue?["isError"] == .bool(false), "got: \(second)")
        let secondData = try #require(data(second), "repeat discard-only confirm must return data; got: \(second)")
        #expect(outcomeStatuses(secondData) == Array(repeating: "already_discarded", count: ids.count))
        #expect(secondData["discarded_branch_ids"] == nil)
        #expect(outcomeIDs(secondData) == sortedLowercase(ids))
    }

    /// V-b2 (dispatch): a discard-only confirm that names an active branch which is
    /// not disqualified is refused, naming the first such id in sorted order. The
    /// check covers every id before any discard, so nothing is discarded.
    @Test("discard-only confirm refuses an active branch that is not disqualified, naming the first sorted id")
    func migrationConfirmDiscardOnlyRefusesLiveBranches() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let first = try await NeuronKit.deriveBranch(name: "plain one", from: handle, in: kit, now: fixtureCaptureInstant)
        let second = try await NeuronKit.deriveBranch(name: "plain two", from: handle, in: kit, now: fixtureCaptureInstant)
        let ids = [first.branchID, second.branchID].map { $0.uuidString.lowercased() }
        let named = sortedLowercase(ids)[0]

        let result = try await confirm(dispatcher, winner: nil, discard: ids)
        #expect(result.objectValue?["isError"] == .bool(true), "got: \(result)")
        let error = try #require(
            result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(error["code"] == .string("orchestration_unavailable"), "got: \(error)")
        #expect(
            error["message"] == .string("discard branch \(named) that is not disqualified"),
            "got: \(error)")
        #expect(error["retryable"] == .bool(false), "got: \(error)")
        for branchID in [first.branchID, second.branchID] {
            let lookup = await kit.branchHandle(for: branchID)
            let branch = try #require(lookup)
            #expect(branch.status == .active, "a refused discard-only confirm must discard nothing")
        }
    }

    /// V-b3 (dispatch): a discard-only confirm is all-or-nothing at the ARIA
    /// surface. A listed id that is refused (here an unknown id that sorts last)
    /// leaves a discardable id that sorts before it untouched: the disqualified
    /// branch stays active, because the check covers every id before any discard.
    @Test("discard-only confirm refusing a later unknown id leaves an earlier disqualified branch active")
    func migrationConfirmDiscardOnlyRefusalDiscardsNothing() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let run = try await runMigration(
            dispatcher, tag: "blank", entries: [(id: "blank-a", content: "")],
            latticeCodes: ["000", "100"])
        #expect(run["winner_branch_id"] == nil, "a run whose every plan is disqualified names no winner")
        let disqualified = try #require(disqualifiedIDs(run).first)
        // Sorts after every v4 uuid, so a discard-as-you-go confirm would discard
        // the disqualified id first and only then refuse this one.
        let unknown = "ffffffff-ffff-4fff-bfff-ffffffffffff"

        let result = try await confirm(dispatcher, winner: nil, discard: [disqualified, unknown])
        #expect(result.objectValue?["isError"] == .bool(true), "got: \(result)")
        let error = try #require(
            result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(error["code"] == .string("orchestration_unavailable"), "got: \(error)")
        #expect(error["message"] == .string("discard unknown branch \(unknown)"), "got: \(error)")
        #expect(error["retryable"] == .bool(false), "got: \(error)")

        let branchID = try #require(UUID(uuidString: disqualified))
        let lookup = await kit.branchHandle(for: branchID)
        let branch = try #require(lookup)
        #expect(branch.status == .active, "a refused discard-only confirm must discard nothing")
    }

    /// V-e (dispatch): a disqualified branch named as winner is refused with the
    /// fixed operational envelope. The refusal stays retryable, as for every other
    /// lower refusal of a winner (unknown, disqualified or terminal).
    @Test("moot_migration_confirm refuses a disqualified winner as a retryable orchestration_unavailable")
    func migrationConfirmDisqualifiedWinnerIsRetryable() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let run = try await runMigration(
            dispatcher, tag: "dq", entries: [(id: "dq-blank", content: "")], latticeCodes: ["100"])
        let disqualified = try #require(disqualifiedIDs(run).first)
        let result = try await confirm(dispatcher, winner: disqualified, discard: [])
        try expectOrchestrationUnavailable(result, tool: "moot_migration_confirm")
    }

    /// An unknown branch id is refused with the same typed envelope.
    @Test("moot_migration_confirm with an unknown branch is an orchestration_unavailable refusal")
    func migrationConfirmUnknownBranchIsOrchestrationUnavailable() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        let result = try await dispatcher.dispatch(name: "moot_migration_confirm", arguments: .object([
            "winner_branch_id": .string("00000000-0000-0000-0000-000000000000"),
        ]))
        try expectOrchestrationUnavailable(result, tool: "moot_migration_confirm")
    }

    // MARK: - confirm fixtures

    /// Two entries with real content: a run over them selects a winner.
    private func cleanEntries(_ tag: String) -> [(id: String, content: String)] {
        [
            (id: "\(tag)-a", content: "\(tag) topic about felines"),
            (id: "\(tag)-b", content: "\(tag) topic about canines"),
        ]
    }

    /// The branch ids of a confirm reply's discard outcomes, in reply order.
    private func outcomeIDs(_ confirmData: [String: JSONValue]) -> [String] {
        (confirmData["discard_outcomes"]?.arrayValue ?? []).compactMap {
            $0.objectValue?["branch_id"]?.stringValue
        }
    }

    /// The statuses of a confirm reply's discard outcomes, in reply order.
    private func outcomeStatuses(_ confirmData: [String: JSONValue]) -> [String] {
        (confirmData["discard_outcomes"]?.arrayValue ?? []).compactMap {
            $0.objectValue?["status"]?.stringValue
        }
    }

    /// Lowercase canonical ids in sorted order, the order the wire uses.
    private func sortedLowercase(_ ids: [String]) -> [String] {
        ids.map { $0.lowercased() }.sorted()
    }
}
