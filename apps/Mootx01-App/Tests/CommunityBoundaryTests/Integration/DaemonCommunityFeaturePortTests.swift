// Kept over 150 lines: one suite's tests of the Community feature adapters' provider tuple and re-admission after daemon failures; test files here are split only past 300 lines.
import AriaMCPWire
import ServingLib
import Foundation
import MootCommunityGateway
@testable import MootCommunityUI
import Testing

@Suite("Community production feature adapters")
struct DaemonCommunityFeaturePortTests {
    @MainActor
    @Test("Community recall uses the negotiated stable provider tuple on its daemon caller")
    func communityRecallCarriesStableProviderTuple() async throws {
        let estateID: UUID = UUID(uuidString: "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA")!
        let receipt: CommunityEstateReceipt = CommunityEstateReceipt(
            estate: CommunityEstateSummary(id: estateID, name: "Home", schemaVersion: "1.1"),
            receiptID: UUID(uuidString: "BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB")!
        )
        let transport: CommunityRecallTransport = CommunityRecallTransport()
        let contract: FirstPartyProviderClientContract = FirstPartyProviderClientContract.current
        let compatibility: FirstPartyProviderCompatibility = FirstPartyProviderCompatibility(
            contractVersion: contract.contractVersion,
            ariaSupportedVersion: contract.ariaSupportedVersion,
            capabilityDigest: contract.capabilityDigest
        )
        let caller: MootCaller = MootCaller(
            transport: transport,
            serverName: DaemonContract.serverName,
            estateIdentity: .daemon(
                estate: estateID,
                service: DaemonContract.serviceIdentifier
            ),
            firstPartyProviderCompatibility: compatibility
        )
        let model: CommunityAppModel = CommunityAppModel(
            connector: ReadyConnectionFixture(caller: caller, estateID: estateID),
            setupService: LifecycleFixture(states: [.ready(receipt)]),
            captureService: UnavailableCommunityCaptureService(),
            reviewPort: FakeReviewPort(),
            obsidianPort: FakeObsidianPort(),
            transferPort: FakeTransferPort(),
            lanPort: FakeLANPort()
        )

        await model.start()
        model.recallQuery = "quarterly planning"
        await model.recall()

        let request: JSONRPCRequest = try #require(await transport.memorySearchRequest())
        let params: [String: JSONValue] = try #require(request.params?.objectValue)
        #expect(params["name"] == .string("moot_memory_search"))
        #expect(params["first_party_provider"] == compatibility.jsonValue)
        #expect(params["first_party_provider"]?.objectValue?.count == 3)
        guard case .results(let rows, _) = model.recallOutcome else {
            Issue.record("Community recall did not compose the daemon result")
            return
        }
        #expect(rows.map(\.subject) == ["Quarterly planning is Thursday"])
    }

    @MainActor
    @Test("Community recall re-admits once after daemon transport failure")
    func communityRecallReplacesFailedCaller() async throws {
        let estateID = UUID(uuidString: "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA")!
        let receipt = CommunityEstateReceipt(
            estate: CommunityEstateSummary(id: estateID, name: "Home", schemaVersion: "1.1"),
            receiptID: UUID(uuidString: "BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB")!
        )
        let failedTransport = RestartingCommunityTransport(failingTool: "moot_memory_search")
        let replacementTransport = RestartingCommunityTransport()
        let connector = SequencedReadyConnectionFixture(
            callers: [
                communityCaller(transport: failedTransport, estateID: estateID),
                communityCaller(transport: replacementTransport, estateID: estateID),
            ],
            estateID: estateID
        )
        let model = CommunityAppModel(
            connector: CommunityDaemonConnections.recovering(connector),
            setupService: LifecycleFixture(states: [.ready(receipt)]),
            captureService: UnavailableCommunityCaptureService(),
            reviewPort: FakeReviewPort(),
            obsidianPort: FakeObsidianPort(),
            transferPort: FakeTransferPort(),
            lanPort: FakeLANPort()
        )

        await model.start()
        model.recallQuery = "quarterly planning"
        await model.recall()

        #expect(await connector.connectCount() == 2)
        let request = try #require(await replacementTransport.request(for: "moot_memory_search"))
        #expect(request.params?.objectValue?["name"] == .string("moot_memory_search"))
        #expect(request.params?.objectValue?["first_party_provider"] == communityCompatibility.jsonValue)
        guard case .results(let rows, _) = model.recallOutcome else {
            Issue.record("Community recall did not compose the replacement daemon result")
            return
        }
        #expect(rows.map(\.subject) == ["Quarterly planning is Thursday"])
    }

    @MainActor
    @Test("Community capture re-admits but does not replay an ambiguous mutation")
    func communityCaptureDoesNotReplayAfterResponseLoss() async throws {
        let estateID = UUID(uuidString: "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA")!
        let receipt = CommunityEstateReceipt(
            estate: CommunityEstateSummary(id: estateID, name: "Home", schemaVersion: "1.1"),
            receiptID: UUID(uuidString: "BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB")!
        )
        let failedTransport = RestartingCommunityTransport(failingTool: "moot_community_capture")
        let replacementTransport = RestartingCommunityTransport()
        let connector = SequencedReadyConnectionFixture(
            callers: [
                communityCaller(transport: failedTransport, estateID: estateID),
                communityCaller(transport: replacementTransport, estateID: estateID),
            ],
            estateID: estateID
        )
        let model = CommunityAppModel(
            connector: CommunityDaemonConnections.recovering(connector),
            setupService: LifecycleFixture(states: [.ready(receipt)]),
            reviewPort: FakeReviewPort(),
            obsidianPort: FakeObsidianPort(),
            transferPort: FakeTransferPort(),
            lanPort: FakeLANPort()
        )

        await model.start()
        model.captureModel.subject = "Restart-safe capture"
        model.captureModel.body = "The resident daemon restarted during this capture."
        await model.captureModel.submit()

        #expect(await connector.connectCount() == 2)
        let failedRequest = try #require(await failedTransport.request(for: "moot_community_capture"))
        let failedArguments = try #require(
            failedRequest.params?.objectValue?["arguments"]?.objectValue
        )
        #expect(failedArguments["requestID"]?.stringValue != nil)
        #expect(await replacementTransport.request(for: "moot_community_capture") == nil)
        #expect(
            failedRequest.params?.objectValue?["first_party_provider"]
                == communityCompatibility.jsonValue
        )
        #expect(
            model.captureModel.outcome
                == .failed(reason: DaemonOperationReplayPolicy.ambiguousOutcomeReason)
        )
    }

    @Test("Community admitted mutation loses its response, then the next call is never sent")
    func communityLostLeaseThenNotSent() async throws {
        let estateID = UUID(uuidString: "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA")!
        let transport = RestartingCommunityTransport(failingTool: "moot_community_capture")
        let connector = SequencedReadyConnectionFixture(
            callers: [communityCaller(transport: transport, estateID: estateID)],
            estateID: estateID
        )
        let recovering = RecoveringCommunityDaemonConnector(connector: connector)
        let connection = await recovering.connect()
        let caller = try #require(connection.caller)
        #expect(connection.state == .ready(.daemon(
            estate: estateID, service: DaemonContract.serviceIdentifier
        )))

        let attempted = await caller.callToolFull("moot_community_capture", arguments: [:])
        #expect(attempted.failureDisposition == .ambiguous)
        #expect(attempted.text == DaemonOperationReplayPolicy.ambiguousOutcomeMessage)
        #expect(await transport.requestCount(for: "moot_community_capture") == 1)
        #expect(await connector.connectCount() == 2)

        let unsent = await caller.callToolFull("moot_community_capture", arguments: [:])
        #expect(unsent.isError)
        #expect(unsent.failureDisposition == .notSent)
        #expect(unsent.requestJSON == "")
        #expect(await transport.requestCount(for: "moot_community_capture") == 1)
        #expect(await connector.connectCount() == 3)
    }
}
