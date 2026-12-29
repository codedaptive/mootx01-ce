// AriaV2OrchestrationLowerTests+Migration.swift: the lower migration adapter: won, disqualified
// and live branches, discard-only confirms and their instant, and the active-branch cap.

import Foundation
@testable import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
import Testing
@testable import AriaMCP

extension AriaV2OrchestrationLowerTests {
    /// V-a (lower): a by-id Won loser. The first run's winner is promoted, so it
    /// reads `won`. The second run names a new winner and lists the won branch
    /// among its discards. The adapter refuses the whole confirm with
    /// `confirmation_refused`, and nothing moves: the new winner stays active and
    /// the won branch stays won.
    @Test("confirm that discards a won branch is refused as confirmation_refused and moves nothing")
    func wonLoserConfirmationIsRefusedWithoutMovingBranches() async throws {
        let (kit, handle, provider) = try await openMigrationProvider("aria-v2-migration-won-loser")
        let context = migrationContext(handle)
        let firstRun = try await runMigration(
            provider, handle: handle, tag: "won", entries: cleanEntries("won"), latticeCodes: ["000", "100"])
        let wonLoser = try #require(firstRun.winnerBranchID)
        let promote = try confirmRequest(winner: wonLoser, discard: [])
        _ = try await provider.confirmMigration(promote, context: context)
        #expect(await kit.branchHandle(for: wonLoser)?.status == .won, "the first winner must be promoted")

        let secondRun = try await runMigration(
            provider, handle: handle, tag: "live", entries: cleanEntries("live"), latticeCodes: ["000", "100"])
        let winner = try #require(secondRun.winnerBranchID)
        let refused = try confirmRequest(winner: winner, discard: [wonLoser])
        do {
            _ = try await provider.confirmMigration(refused, context: context)
            Issue.record("discarding a won branch must be refused")
        } catch let error as AriaV2OrchestrationLowerError {
            #expect(error.code == "confirmation_refused", "got: \(error)")
        }
        #expect(await kit.branchHandle(for: winner)?.status == .active, "a refused confirm must not promote the winner")
        #expect(await kit.branchHandle(for: wonLoser)?.status == .won, "a refused confirm must not change the won loser")
    }

    /// V-b (lower): a run with no winner. Every plan is disqualified, so a
    /// discard-only confirm discards all of them. The receipt names no promoted
    /// branch and reports `discarded` for each id. Repeating the call reports
    /// `alreadyDiscarded` for each id.
    @Test("discard-only confirm discards every disqualified branch and repeats as alreadyDiscarded")
    func discardOnlyConfirmationDiscardsDisqualifiedBranches() async throws {
        let (kit, handle, provider) = try await openMigrationProvider("aria-v2-migration-discard-only")
        let context = migrationContext(handle)
        let run = try await runMigration(
            provider, handle: handle, tag: "blank", entries: [(id: "blank-a", content: "")],
            latticeCodes: ["000", "100"])
        #expect(run.winnerBranchID == nil, "a run whose every plan is disqualified names no winner")
        let ids = run.disqualified.map(\.branchID).sorted { $0.uuidString.lowercased() < $1.uuidString.lowercased() }
        #expect(ids.count == 2, "both plans must be disqualified; got: \(ids.count)")

        let discard = try confirmRequest(winner: nil, discard: ids)
        let receipt = try await provider.confirmMigration(discard, context: context)
        let promoted: UUID? = receipt.promotedBranchID
        #expect(promoted == nil, "a discard-only receipt names no promoted branch")
        #expect(receipt.discardedBranchIDs == ids)
        #expect(receipt.discardOutcomes.map(\.status) == [.discarded, .discarded])
        for id in ids {
            #expect(await kit.branchHandle(for: id)?.status == .discarded, "branch \(id) must read discarded")
        }

        let repeated = try await provider.confirmMigration(discard, context: context)
        #expect(repeated.discardOutcomes.map(\.status) == [.alreadyDiscarded, .alreadyDiscarded])
    }

    /// V-b2 (lower): a discard-only confirm that names live branches which are not
    /// disqualified is refused as `confirmation_refused`. Nothing is discarded.
    @Test("discard-only confirm refuses live branches as confirmation_refused and discards none")
    func discardOnlyConfirmationRefusesLiveBranches() async throws {
        let (kit, handle, provider) = try await openMigrationProvider("aria-v2-migration-live-refusal")
        let context = migrationContext(handle)
        let first = try await NeuronKit.deriveBranch(name: "plain one", from: handle, in: kit, now: fixtureCaptureInstant)
        let second = try await NeuronKit.deriveBranch(name: "plain two", from: handle, in: kit, now: fixtureCaptureInstant)
        let refused = try confirmRequest(winner: nil, discard: [first.branchID, second.branchID])
        do {
            _ = try await provider.confirmMigration(refused, context: context)
            Issue.record("discarding live branches must be refused")
        } catch let error as AriaV2OrchestrationLowerError {
            #expect(error.code == "confirmation_refused", "got: \(error)")
        }
        for branchID in [first.branchID, second.branchID] {
            #expect(await kit.branchHandle(for: branchID)?.status == .active,
                    "a refused discard-only confirm must discard nothing")
        }
    }

    /// A discard-only confirm discards at the request's instant: each released
    /// branch's sentinel estate is created at `context.now()`, not the wall clock.
    @Test("discard-only confirm stamps the context instant on each released branch")
    func discardOnlyConfirmationStampsTheContextInstant() async throws {
        let (kit, handle, provider) = try await openMigrationProvider("aria-v2-migration-discard-instant")
        let run = try await runMigration(
            provider, handle: handle, tag: "instant", entries: [(id: "instant-blank", content: "")],
            latticeCodes: ["000", "100"])
        let ids = run.disqualified.map(\.branchID)
        #expect(ids.count == 2, "both plans must be disqualified; got: \(ids.count)")
        // 2027-05-11T01:46:40Z: later than the fixture instant and far from the
        // wall clock, so a discard stamped with `Date()` cannot match it.
        let confirmInstant = Date(timeIntervalSince1970: 1_810_000_000)
        let context = AriaV2OrchestrationContext(
            estateID: handle.estateUUID, serverIdentity: "test", sessionID: "test", now: { confirmInstant })

        _ = try await provider.confirmMigration(try confirmRequest(winner: nil, discard: ids), context: context)
        for id in ids {
            let branch = try #require(await kit.branchHandle(for: id) as? EstateBranch)
            #expect(try await branch.branchEstate.manifest.createdAt == confirmInstant, "branch \(id)")
        }
    }

    /// V-c (lower): four no-winner runs of 17 plans each. Without discards the
    /// fourth run would take the estate past 64 active branches, because a
    /// disqualified branch is marked and stays active. Each run's disqualified
    /// branches are therefore discarded before the next run derives.
    @Test("four 17-plan no-winner runs derive when each run is discarded before the next")
    func repeatedNoWinnerRunsStayUnderTheBranchCap() async throws {
        let (_, handle, provider) = try await openMigrationProvider("aria-v2-migration-cap")
        let context = migrationContext(handle)
        let codes = (0..<17).map { String(100 + $0) }
        for index in 0..<4 {
            let result = try await runMigration(
                provider, handle: handle, tag: "cap\(index)",
                entries: [(id: "cap\(index)-blank", content: "")], latticeCodes: codes)
            #expect(result.winnerBranchID == nil, "run \(index) must name no winner")
            let ids = result.disqualified.map(\.branchID)
            #expect(ids.count == 17, "run \(index) must disqualify all 17 plans; got \(ids.count)")
            let receipt = try await provider.confirmMigration(
                try confirmRequest(winner: nil, discard: ids), context: context)
            #expect(receipt.discardOutcomes.allSatisfy { $0.status == .discarded },
                    "run \(index) discards must all be observed as discarded")
        }
    }

    /// Control for V-c (lower). Three runs leave 51 active branches, so the fourth
    /// run cannot derive its 17 plans and the adapter fails it with the
    /// active-branch quota error. The wire code is pinned in the dispatch suite.
    @Test("without discards the fourth 17-plan run fails in the lower adapter")
    func undiscardedRunsExceedTheBranchCap() async throws {
        let (_, handle, provider) = try await openMigrationProvider("aria-v2-migration-cap-control")
        let codes = (0..<17).map { String(100 + $0) }
        for index in 0..<3 {
            _ = try await runMigration(
                provider, handle: handle, tag: "held\(index)",
                entries: [(id: "held\(index)-blank", content: "")], latticeCodes: codes)
        }
        do {
            _ = try await runMigration(
                provider, handle: handle, tag: "held3",
                entries: [(id: "held3-blank", content: "")], latticeCodes: codes)
            Issue.record("a fourth 17-plan run without discards must not derive")
        } catch GeniusLocusKitError.activeBranchQuotaExceeded(let active, let maximum) {
            // The cap is `GeniusLocusKit.maxActiveBranches` (64), enforced by
            // `checkActiveBranchQuota` in GeniusLocusKit `Verbs/VerbSurface.swift`.
            // It is internal to GeniusLocusKit, so the literal stands in for it.
            // The quota error passes through MigrationBenchmark and the adapter
            // unchanged, so the control pins the limit the run hit. The run
            // derives its plans concurrently and the quota check is not atomic
            // with the insert, so the count the error reports can pass 64.
            #expect(active >= maximum, "got active: \(active)")
            #expect(maximum == 64, "got maximum: \(maximum)")
        }
    }

    /// V-e (lower): a disqualified branch named as winner is refused with
    /// `disqualified_branch`, not `terminal_branch`. The branch is marked, not
    /// terminal, so it stays active after the refusal.
    @Test("a marked disqualified winner is refused as disqualified_branch, not terminal")
    func disqualifiedWinnerIsRefusedAsDisqualified() async throws {
        let (kit, handle, provider) = try await openMigrationProvider("aria-v2-migration-disqualified-winner")
        let context = migrationContext(handle)
        let run = try await runMigration(
            provider, handle: handle, tag: "dq", entries: [(id: "dq-blank", content: "")],
            latticeCodes: ["100"])
        let disqualified = try #require(run.disqualified.first?.branchID)
        let refused = try confirmRequest(winner: disqualified, discard: [])
        do {
            _ = try await provider.confirmMigration(refused, context: context)
            Issue.record("a disqualified winner must be refused")
        } catch let error as AriaV2OrchestrationLowerError {
            #expect(error.code == "disqualified_branch", "got: \(error)")
        }
        #expect(await kit.branchHandle(for: disqualified)?.status == .active,
                "a refused disqualified winner must stay active")
    }

    // MARK: - migration fixtures

    /// Opens a fresh in-memory estate and the lower provider over it, with the
    /// same setup as `productionConfirmationOrdersObservedCleanup`.
    private func openMigrationProvider(_ ownerIdentifier: String) async throws
        -> (GeniusLocusKit, EstateHandle, AriaV2GeniusLocusOrchestrationProvider) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: ownerIdentifier)
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixtureCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixtureCaptureInstant)
        let provider = AriaV2GeniusLocusOrchestrationProvider(
            kit: kit, handle: handle, federationSources: [])
        return (kit, handle, provider)
    }

    private func migrationContext(_ handle: EstateHandle) -> AriaV2OrchestrationContext {
        .init(estateID: handle.estateUUID, serverIdentity: "test", sessionID: "test")
    }

    /// Two entries with real content, so a run over them selects a winner.
    private func cleanEntries(_ tag: String) -> [(id: String, content: String)] {
        [
            (id: "\(tag)-a", content: "\(tag) topic about felines"),
            (id: "\(tag)-b", content: "\(tag) topic about canines"),
        ]
    }

    /// Runs the lower migration. Each plan gets its own room and a name carrying
    /// `tag`, so runs never share a plan name.
    private func runMigration(
        _ provider: AriaV2GeniusLocusOrchestrationProvider, handle: EstateHandle, tag: String,
        entries: [(id: String, content: String)], latticeCodes: [String]
    ) async throws -> AriaV2MigrationData {
        let entryValues: [JSONValue] = entries.map { entry in .object([
            "id": .string(entry.id), "content": .string(entry.content),
        ]) }
        let planValues: [JSONValue] = latticeCodes.enumerated().map { index, code in .object([
            "name": .string("\(tag)-plan-\(index)"), "room": .string("\(tag)-room-\(index)"),
            "latticeCode": .string(code), "embeddingModelID": .string("test-model-v1"),
        ]) }
        let request = try AriaV2RunMigrationRequest(arguments: .object([
            "corpusName": .string("\(tag)-corpus"),
            "entries": .array(entryValues),
            "plans": .array(planValues),
        ]))
        return try await provider.runMigration(request, context: migrationContext(handle))
    }

    /// Decodes a confirm request through the production decoder. The winner key
    /// is omitted when nil, and the discard key when empty.
    private func confirmRequest(winner: UUID?, discard: [UUID]) throws -> AriaV2ConfirmMigrationRequest {
        var arguments: [String: JSONValue] = [:]
        if let winner { arguments["winner_branch_id"] = .string(winner.uuidString) }
        if !discard.isEmpty {
            arguments["discard_branch_ids"] = .array(discard.map { .string($0.uuidString) })
        }
        return try AriaV2ConfirmMigrationRequest(arguments: .object(arguments))
    }
}
