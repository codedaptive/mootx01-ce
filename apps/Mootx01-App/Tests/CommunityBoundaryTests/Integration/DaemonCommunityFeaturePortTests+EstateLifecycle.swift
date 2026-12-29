import AriaMCPWire
import Foundation
import MootCommunityGateway
@testable import MootCommunityUI
import Testing

extension DaemonCommunityFeaturePortTests {

    @Test("estate lifecycle readiness is decoded from the daemon receipt")
    func estateLifecycleWire() async {
        let estateID = UUID(uuidString: "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA")!
        let receiptID = UUID(uuidString: "BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB")!
        let caller = FeatureCallerFixture(responses: [
            "moot_community_estate_inspect": .object([
                "state": .string("ready"),
                "receipt": .object([
                    "receiptID": .string(receiptID.uuidString),
                    "estate": .object([
                        "id": .string(estateID.uuidString),
                        "name": .string("Home"),
                        "schemaVersion": .string("1.1"),
                    ]),
                ]),
            ]),
        ])
        let box = CommunityFeatureCallerBox()
        await box.attach(caller)

        let state = await DaemonCommunityEstateLifecycleService(callerBox: box).inspect()

        #expect(state == .ready(CommunityEstateReceipt(
            estate: CommunityEstateSummary(id: estateID, name: "Home", schemaVersion: "1.1"),
            receiptID: receiptID
        )))
    }

    @MainActor
    @Test("main content waits for a matching daemon lifecycle receipt")
    func estateReadinessRequiresReceipt() async {
        let estateID = UUID(uuidString: "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA")!
        let estate = CommunityEstateSummary(id: estateID, name: "Home", schemaVersion: "1.1")
        let receipt = CommunityEstateReceipt(
            estate: estate,
            receiptID: UUID(uuidString: "BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB")!
        )
        let caller = FeatureCallerFixture(responses: [:])
        let connector = ReadyConnectionFixture(caller: caller, estateID: estateID)
        let lifecycle = LifecycleFixture(states: [.needsCreation, .ready(receipt)])
        let model = CommunityAppModel(connector: connector, setupService: lifecycle)

        await model.start()
        #expect(!model.isEstateReady)
        #expect(model.setupModel.state == .needsCreation)

        await model.start()
        #expect(model.isEstateReady)
        #expect(model.setupModel.state == .ready(receipt))
    }

    @MainActor
    @Test("a lifecycle receipt for another estate is refused")
    func estateReceiptMustMatchDescriptor() async {
        let descriptorEstateID = UUID(uuidString: "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA")!
        let otherEstate = CommunityEstateSummary(
            id: UUID(uuidString: "CCCCCCCC-CCCC-CCCC-CCCC-CCCCCCCCCCCC")!,
            name: "Other",
            schemaVersion: "1.1"
        )
        let receipt = CommunityEstateReceipt(
            estate: otherEstate,
            receiptID: UUID(uuidString: "DDDDDDDD-DDDD-DDDD-DDDD-DDDDDDDDDDDD")!
        )
        let caller = FeatureCallerFixture(responses: [:])
        let model = CommunityAppModel(
            connector: ReadyConnectionFixture(caller: caller, estateID: descriptorEstateID),
            setupService: LifecycleFixture(states: [.ready(receipt)])
        )

        await model.start()

        #expect(model.connectionState == .blocked(reason: "estate-identity-mismatch"))
        #expect(model.estateIdentity == nil)
        #expect(!model.isEstateReady)
    }

    @MainActor
    @Test("reconnect restores canonical review session and running transfer job")
    func reconnectRestoresCanonicalFeatureState() async {
        let estateID = UUID(uuidString: "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA")!
        let receipt = CommunityEstateReceipt(
            estate: CommunityEstateSummary(id: estateID, name: "Home", schemaVersion: "1.1"),
            receiptID: UUID(uuidString: "BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB")!
        )
        let sessionID = UUID(uuidString: "CCCCCCCC-CCCC-4CCC-8CCC-CCCCCCCCCCCC")!
        let initialSession = Fakes.session(
            id: sessionID,
            kind: .morning,
            sections: [Fakes.section(title: "Before restart")],
            status: .inProgress
        )
        let restoredSession = Fakes.session(
            id: sessionID,
            kind: .morning,
            sections: [Fakes.section(title: "After restart")],
            status: .inProgress
        )
        let reviewPort = FakeReviewPort(sessionResults: [.morning: .session(initialSession)])
        let transferPort = FakeTransferPort(jobStatusOutcome: .status(
            jobID: TransferFakes.primaryJobID,
            state: .running(progress: TransferProgress(processed: 3, total: 10))
        ))
        let caller = FeatureCallerFixture(responses: [:])
        let model = CommunityAppModel(
            connector: ReadyConnectionFixture(caller: caller, estateID: estateID),
            setupService: LifecycleFixture(states: [.ready(receipt), .ready(receipt)]),
            reviewPort: reviewPort,
            obsidianPort: FakeObsidianPort(),
            transferPort: transferPort,
            lanPort: FakeLANPort()
        )

        await model.start()
        await model.reviewCenterModel.loadSession(kind: .morning)
        await model.transferModel.selectImportSource()
        await model.transferModel.planImport()
        await model.transferModel.executeImport()
        #expect(model.reviewCenterModel.activeSession?.orderedSections.first?.title == "Before restart")
        #expect(model.transferModel.importJobState == .running(
            progress: TransferProgress(processed: 3, total: 10)
        ))

        await reviewPort.setSession(.session(restoredSession), for: .morning)
        let completedCounts = TransferFakes.successCounts(transferred: 10)
        await transferPort.setJobStatusOutcome(.status(
            jobID: TransferFakes.primaryJobID,
            state: .completed(counts: completedCounts, receipt: "receipt-after-restart")
        ))

        await model.start()

        #expect(model.reviewCenterModel.activeSession?.id == sessionID)
        #expect(model.reviewCenterModel.activeSession?.orderedSections.first?.title == "After restart")
        #expect(model.transferModel.importJobID == TransferFakes.primaryJobID)
        #expect(model.transferModel.importJobState == .completed(
            counts: completedCounts,
            receipt: "receipt-after-restart"
        ))
    }
}
