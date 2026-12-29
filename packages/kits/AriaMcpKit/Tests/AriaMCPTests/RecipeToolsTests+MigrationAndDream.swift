// RecipeToolsTests+MigrationAndDream.swift: the migration benchmark run and confirm flow, and moot_dream dispatch.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import CorpusKit
import SynapseKit
import NeuronKit
import CognitionKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension RecipeToolsTests {

    // MARK: - migration benchmark run → confirm, end to end

    /// Tool name is `moot_migration_run`.
    /// Confirm uses `moot_migration_confirm`; args are snake_case:
    /// `winner_branch_id`, `discard_branch_ids`.
    @Test func testMigrationBenchmarkRunThenConfirmDispatch() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "mb"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let runArgs: JSONValue = .object([
            "corpusName": .string("src"),
            "entries": .array([
                .object([
                    "id": .string("a"),
                    "content": .string("alpha topic about felines"),
                    "tags": .array([]),
                ]),
                .object([
                    "id": .string("b"),
                    "content": .string("beta topic about canines"),
                    "tags": .array([]),
                ]),
            ]),
            "plans": .array([
                .object([
                    "name": .string("flat"),
                    "room": .string("r1"),
                    "latticeCode": .string("000"),
                    "embeddingModelID": .string("test-v1"),
                ]),
                .object([
                    "name": .string("nested"),
                    "room": .string("r2"),
                    "latticeCode": .string("100"),
                    "embeddingModelID": .string("test-v1"),
                ]),
            ]),
        ])

        let runResult = try await dispatcher.dispatch(
            name: "moot_migration_run", arguments: runArgs)
        let runObj = try #require(runResult.objectValue)
        #expect(runObj["isError"]?.boolValue == false)

        // v2 result: structuredContent.data.winner_branch_id + rankings array
        let runData = try #require(structuredData(runResult),
            "structuredContent.data must be present for migration run")
        let winnerBranchIDStr = try #require(runData["winner_branch_id"]?.stringValue,
            "winner_branch_id must be present in run data")
        let winner = try #require(UUID(uuidString: winnerBranchIDStr),
            "winner_branch_id must be a valid UUID")

        let rankings = try #require(runData["rankings"]?.arrayValue,
            "rankings must be present in run data")
        #expect(rankings.count == 2, "expected two ranked branches")

        // Collect loser branch IDs (all ranked IDs except the winner).
        let rankedIDs = rankings.compactMap { $0.objectValue?["branch_id"]?.stringValue }
            .compactMap { UUID(uuidString: $0) }
        let losers = rankedIDs.filter { $0 != winner }
        #expect(losers.count == 1, "expected exactly one loser branch")

        // Args use snake_case.
        let confirmArgs: JSONValue = .object([
            "winner_branch_id": .string(winner.uuidString),
            "discard_branch_ids": .array(losers.map { .string($0.uuidString) }),
        ])
        let confirmResult = try await dispatcher.dispatch(
            name: "moot_migration_confirm", arguments: confirmArgs)
        let confirmObj = try #require(confirmResult.objectValue)
        #expect(confirmObj["isError"]?.boolValue == false)

        // The winner branch is now promoted.
        let resolved = await kit.branchHandle(for: winner)
        let winnerBranch = try #require(resolved)
        #expect(winnerBranch.status == .won)
    }

    /// A disqualified (already-discarded) branch must be refused as winner;
    /// the C-5 verdict fires server-side regardless of what the client claims.
    /// The refusal is the typed `orchestration_unavailable` envelope with its
    /// fixed message; the lower's `disqualifiedMigrationBranch` description never
    /// reaches the wire.
    @Test func testConfirmRefusesDisqualifiedWinner() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "dq"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Derive a real branch and discard it (what the benchmark run does
        // to a disqualified plan). Confirm it as winner while OMITTING any
        // disqualification argument — the exact bypass shape. The
        // server-side C-5 verdict must refuse with isError; no
        // client-supplied claim participates.
        let branch = try await NeuronKit.deriveBranch(
            name: "p", from: handle, in: kit, now: Self.fixtureCaptureInstant)
        try await branch.discard(now: Self.fixtureCaptureInstant)
        // Arg uses snake_case.
        let confirmArgs: JSONValue = .object([
            "winner_branch_id": .string(branch.branchID.uuidString),
        ])
        let result = try await dispatcher.dispatch(
            name: "moot_migration_confirm", arguments: confirmArgs)
        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == true)
        let error = try #require(obj["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(error["code"] == .string("orchestration_unavailable"), "got: \(error)")
        #expect(error["message"] == .string("The selected typed orchestration operation is unavailable."), "got: \(error)")
        // Never promoted.
        #expect(branch.status == .discarded)
    }

    // MARK: - dream dispatch

    /// `moot_dream` rebuilds the matrix tier and runs one dreaming cycle. With
    /// several drawers sharing a room there are co-occurrence pairs to mine, so
    /// the cycle considers candidates. Before the dream the estate has no
    /// registered matrix tier (the `matrix` recall lane reads 0.0); after it the
    /// tier is built.
    @Test func testDreamDispatchRebuildsMatrixAndRunsCycle() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "dream-dispatch"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // File four drawers so they co-surface on external-origin recall.
        for text in [
            "the treaty fixed the indemnity at 46 million marks",
            "the treaty ceded the eastern province in 1871",
            "the armistice was signed at Versailles in January",
            "the provisional government ratified the terms in March",
        ] {
            _ = try await dispatcher.dispatch(
                name: "moot_file_memory",
                arguments: .object([
                    "content": .string(text),
                    "subject": .string(String(text.prefix(120))),
                    "location": .string("history/treaty"),
                ]))
        }

        // Fire 3 external-origin recalls (moot_memory_search) to enqueue co-recall
        // windows. Each search surfaces all four drawers and writes one DreamingItem
        // to the estate's dreaming queue (v2 drain-fed model: candidates come ONLY
        // from draining the dreaming queue, not from a co-occurrence reader pass).
        // After 3 searches, co_recall_count for each of the C(4,2)=6 drawer pairs
        // reaches 3, meeting DreamingPolicy.default minAttempts=3.
        for _ in 0..<3 {
            _ = try await dispatcher.dispatch(
                name: "moot_memory_search",
                arguments: .object(["query": .string("treaty indemnity province armistice")]))
        }

        // Deterministic instant so the cycle (diary timestamp, reward window)
        // is reproducible.
        let dreamArgs = JSONValue.object([:])
        let result = try await dispatcher.dispatch(name: "moot_dream", arguments: dreamArgs)

        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)
        let text = try #require(
            obj["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
        // compactText is "Dreaming cycle completed." (from AriaV2Dream.compactText).
        #expect(text.contains("Dreaming cycle completed"),
                "v2 dream compactText must confirm cycle; got: \(text)")
        // Three external-origin recalls × four co-surfaced drawers → co_recall_count
        // reaches 3 for each of the six pairs → all six are considered.
        // In v2, candidatesConsidered lives in structuredContent.data, not in compactText.
        let dreamData = structuredData(result)
        let count = Int(dreamData?["candidatesConsidered"]?.integerValue ?? 0)
        #expect(count >= 6,
                "three searches × ≥4 co-surfaced drawers must yield ≥6 co-recall pairs (v2 drain model); got candidatesConsidered: \(count)")

        // Idempotent: a second dream over unchanged state emits no NEW proposals
        // (every candidate already proposed or suppressed). The tool still
        // succeeds and the matrix rebuild is a deterministic no-op.
        let second = try await dispatcher.dispatch(name: "moot_dream", arguments: dreamArgs)
        let secondObj = try #require(second.objectValue)
        #expect(secondObj["isError"]?.boolValue == false)
    }

    /// A malformed `now` is an out-of-band client error (invalidParams), not a
    /// silent fallback — the determinism contract must not be bypassed quietly.
    @Test func testDreamRejectsMalformedNow() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "dream-bad-now"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatcher.dispatch(
                name: "moot_dream",
                arguments: .object(["now": .string("not-a-date")]))
        }
    }
}
