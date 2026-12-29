import Foundation
import ServingLib
import Testing
@testable import AriaMCP

@Suite("ARIA v2 typed orchestration foundation")
struct AriaV2OrchestrationTests {
    private let estateID = UUID(uuidString: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa")!
    private let branchID = UUID(uuidString: "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb")!
    private let loserID = UUID(uuidString: "cccccccc-cccc-4ccc-8ccc-cccccccccccc")!

    /// Twin of Rust `service_forwards_the_dispatch_instant_to_every_provider_method`.
    @Test("Every orchestration provider receives the pinned dispatch instant")
    func serviceForwardsTheDispatchInstantToEveryProviderMethod() async throws {
        let pinned = Date(timeIntervalSince1970: 1_234_567_890.125)
        let provider = FixtureProvider()
        let service = AriaV2Orchestration(provider: provider, context: .init(
            estateID: estateID, serverIdentity: "server", sessionID: "session", now: { pinned }))

        _ = try await service.synthesize(arguments: .object(["query": .string("grounded")]))
        _ = try await service.runMigration(arguments: .object([
            "corpusName": .string("fixture"),
            "entries": .array([.object(["id": .string("one"), "content": .string("fixture")])]),
            "plans": .array([.object(["name": .string("flat"), "room": .string("Planning"), "latticeCode": .string("001"), "embeddingModelID": .string("fixture")])]),
        ]))
        _ = try await service.confirmMigration(arguments: .object([
            "winner_branch_id": .string(branchID.uuidString),
        ]))
        _ = try await service.federatedSearch(arguments: .object([:]))

        #expect(await provider.operations == [.synthesize, .runMigration, .confirmMigration, .federatedSearch])
        #expect(await provider.instants == Array(repeating: pinned, count: 4))
    }

    @Test("Strict canonical requests reject legacy and unknown spelling")
    func strictRequests() async throws {
        let service = orchestration(provider: FixtureProvider())
        await #expect(throws: JSONRPCError.self) {
            _ = try await service.confirmMigration(arguments: .object(["winnerBranchID": .string(branchID.uuidString)]))
        }
        await #expect(throws: JSONRPCError.self) {
            _ = try await service.synthesize(arguments: .object(["unknown": .bool(true)]))
        }
        await #expect(throws: JSONRPCError.self) {
            _ = try await service.federatedSearch(arguments: .object(["limit": .integer(0)]))
        }
    }

    @Test("Synthesize takes a wing scope like the recall operations")
    func synthesizeTakesAWingScope() throws {
        let withWing = try AriaV2SynthesizeRequest(arguments: .object([
            "query": .string("degree graduated"), "wing": .string("Alex Calder"),
        ]))
        #expect(withWing.wing == "Alex Calder")
        let without = try AriaV2SynthesizeRequest(arguments: .object(["query": .string("degree graduated")]))
        #expect(without.wing == nil)
    }

    @Test("Migration evaluation never invokes confirmation")
    func runDoesNotAutoConfirm() async throws {
        let provider = FixtureProvider()
        let response = try await orchestration(provider: provider).runMigration(arguments: .object([
            "corpusName": .string("fixture"),
            "entries": .array([.object(["id": .string("one"), "content": .string("fixture")])]),
            "plans": .array([.object(["name": .string("flat"), "room": .string("Planning"), "latticeCode": .string("001"), "embeddingModelID": .string("fixture")])]),
        ]))
        let value = data(response)
        #expect(value?["winner_branch_id"] == .string(branchID.uuidString.lowercased()))
        #expect(value?["winner_plan_name"] == nil)
        #expect(value?["reports"] == .array([.object([
            "branch_id": .string(branchID.uuidString.lowercased()),
            "query_count": .integer(1),
            "recall_overlap": .double(1),
            "recall_precision": .double(1),
            "mean_reciprocal_rank": .double(1),
            "not_found_in_branch": .array([]),
            "new_in_branch": .array([]),
            "evaluated_at": .string("2026-09-08T00:00:00Z"),
        ])]))
        #expect(await provider.operations == [.runMigration])
    }

    @Test("Confirmation returns only verified cleanup outcomes")
    func confirmationUsesVerifiedOutcomes() async throws {
        let provider = FixtureProvider()
        let response = try await orchestration(provider: provider).confirmMigration(arguments: .object([
            "winner_branch_id": .string(branchID.uuidString),
            "discard_branch_ids": .array([.string(loserID.uuidString)]),
        ]))
        let value = data(response)
        #expect(value?["status"] == .string("promoted"))
        #expect(value?["promoted_branch_id"] == nil)
        #expect(value?["discarded_branch_ids"] == nil)
        #expect(value?["discard_outcomes"]?.arrayValue?.first?.objectValue?["branch_id"] == .string(loserID.uuidString.lowercased()))
        #expect(value?["discard_outcomes"]?.arrayValue?.first?.objectValue?["status"] == .string("discarded"))
        #expect(await provider.operations == [.confirmMigration])
    }

    @Test("Synthesis and federation preserve stable typed identities")
    func readDataCarriesStableIDs() async throws {
        let service = orchestration(provider: FixtureProvider())
        let synthesize = try await service.synthesize(arguments: .object([:]))
        let federated = try await service.federatedSearch(arguments: .object([:]))
        #expect(data(synthesize)?["results"]?.arrayValue?.first?.objectValue?["memory_id"] == .string(FixtureProvider.memoryID.uuidString.lowercased()))
        #expect(data(synthesize)?["results"]?.arrayValue?.first?.objectValue?["excerpt"] == .string("grounded excerpt"))
        #expect(data(federated)?["source_estate_id"] == .string(FixtureProvider.sourceEstateID.uuidString.lowercased()))
        #expect(data(federated)?["requester_estate_id"] == .string(estateID.uuidString.lowercased()))
        #expect(data(federated)?["grant_id"] == .string(FixtureProvider.grantID.uuidString.lowercased()))
    }

    @Test("stable lower migration and federation refusal codes remain distinct")
    func stableLowerRefusalCodes() {
        #expect(AriaV2OrchestrationLowerError.unknownMigrationBranch(branchID).code == "unknown_branch")
        #expect(AriaV2OrchestrationLowerError.disqualifiedMigrationBranch(branchID).code == "disqualified_branch")
        #expect(AriaV2OrchestrationLowerError.terminalMigrationBranch(branchID, status: "won").code == "terminal_branch")
        #expect(AriaV2OrchestrationLowerError.noAuthorizedFederationSource.code == "no_authorized_federation_source")
        #expect(AriaV2OrchestrationLowerError.multipleAuthorizedFederationSources.code == "multiple_authorized_federation_sources")
    }

    /// V-d (decode): a confirm that names neither a winner nor a discard id has
    /// nothing to do, so it is refused at decode with -32602 before any provider
    /// is reached. Both `{}` and `{discard_branch_ids: []}` take that path. The
    /// path is the discard argument in JSONPath, and the message is the contract
    /// wording, so a client can match it.
    @Test("confirm with neither a winner nor a discard id is refused at decode")
    func confirmWithoutWinnerOrDiscardIDsIsRefused() throws {
        let shapes: [JSONValue] = [
            .object([:]),
            .object(["discard_branch_ids": .array([])]),
        ]
        for shape in shapes {
            do {
                _ = try AriaV2ConfirmMigrationRequest(arguments: shape)
                Issue.record("confirm with \(shape) must be refused at decode")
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

    /// V-b (wire): a confirm that names no winner and only discards is reported
    /// as `discarded`. The reply has no `promoted_branch_id` key, and each discard
    /// outcome is listed once.
    @Test("discard-only confirm reports discarded with no promoted branch id")
    func discardOnlyConfirmationReportsDiscarded() async throws {
        let provider = FixtureProvider()
        let response = try await orchestration(provider: provider).confirmMigration(arguments: .object([
            "discard_branch_ids": .array([.string(loserID.uuidString)]),
        ]))
        let value = data(response)
        #expect(value?["status"] == .string("discarded"))
        #expect(value?["promoted_branch_id"] == nil, "a discard-only reply names no promoted branch")
        #expect(value?["discarded_branch_ids"] == nil)
        #expect(value?["discard_outcomes"]?.arrayValue?.first?.objectValue?["branch_id"] == .string(loserID.uuidString.lowercased()))
        #expect(value?["discard_outcomes"]?.arrayValue?.first?.objectValue?["status"] == .string("discarded"))
        #expect(await provider.operations == [.confirmMigration])
    }

    private func orchestration(provider: FixtureProvider) -> AriaV2Orchestration {
        .init(provider: provider, context: .init(estateID: estateID, serverIdentity: "server", sessionID: "session", now: { Date(timeIntervalSince1970: 1_700_000_000) }))
    }

    private func data(_ response: JSONValue) -> [String: JSONValue]? {
        response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
    }

    private actor FixtureProvider: AriaV2OrchestrationProvider {
        static let memoryID = UUID(uuidString: "dddddddd-dddd-4ddd-8ddd-dddddddddddd")!
        static let sourceEstateID = UUID(uuidString: "eeeeeeee-eeee-4eee-8eee-eeeeeeeeeeee")!
        static let grantID = UUID(uuidString: "ffffffff-ffff-4fff-8fff-ffffffffffff")!
        static let fixtureBranchID = UUID(uuidString: "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb")!
        private(set) var operations: [AriaV2OrchestrationOperation] = []
        private(set) var instants: [Date] = []

        func synthesize(_ request: AriaV2SynthesizeRequest, context: AriaV2OrchestrationContext) async throws -> AriaV2SynthesisData {
            _ = request; operations.append(.synthesize)
            instants.append(context.now())
            return .init(
                summary: "grounded", cues: ["grounded"],
                results: [.init(memoryID: Self.memoryID, excerpt: "grounded excerpt")])
        }
        func runMigration(_ request: AriaV2RunMigrationRequest, context: AriaV2OrchestrationContext) async throws -> AriaV2MigrationData {
            _ = request; operations.append(.runMigration)
            instants.append(context.now())
            return .init(
                reports: [.init(
                    branchID: Self.fixtureBranchID,
                    queryCount: 1,
                    recallOverlap: 1,
                    recallPrecision: 1,
                    meanReciprocalRank: 1,
                    notFoundInBranch: [],
                    newInBranch: [],
                    evaluatedAt: "2026-09-08T00:00:00Z"
                )],
                winnerBranchID: Self.fixtureBranchID,
                winnerPlanName: "flat",
                rankings: [],
                disqualified: []
            )
        }
        func confirmMigration(_ request: AriaV2ConfirmMigrationRequest, context: AriaV2OrchestrationContext) async throws -> AriaV2MigrationConfirmationData {
            operations.append(.confirmMigration)
            instants.append(context.now())
            return .init(promotedBranchID: request.winnerBranchID, discardedBranchIDs: request.discardBranchIDs, discardOutcomes: request.discardBranchIDs.map { .init(branchID: $0, status: .discarded) })
        }
        func federatedSearch(_ request: AriaV2FederatedSearchRequest, context: AriaV2OrchestrationContext) async throws -> AriaV2FederatedSearchData {
            _ = request; operations.append(.federatedSearch)
            instants.append(context.now())
            return .init(sourceEstateID: Self.sourceEstateID, requesterEstateID: context.estateID, grantID: Self.grantID, results: [.init(memoryID: Self.memoryID)])
        }
    }
}
