import Foundation
import MootCommunityUI
import Testing

extension CommunityCaptureTests {

    @MainActor
    @Test("refusal identifies the policy field and preserves the complete draft")
    func refusalPreservesDraft() async {
        let service = CaptureFixture(
            choices: .success(makeChoices()),
            outcome: .refused(field: .lanEligibility, reason: "restricted-content")
        )
        let model = CommunityCaptureModel(service: service)
        await model.loadChoices()
        model.subject = "Subject"
        model.body = "Draft body"
        model.lanEligible = true

        await model.submit()

        #expect(model.subject == "Subject")
        #expect(model.body == "Draft body")
        #expect(model.outcome == .refused(field: .lanEligibility, reason: "restricted-content"))
    }

    @MainActor
    @Test("an unknown destination cannot be submitted")
    func invalidDestinationIsBlocked() async {
        let service = CaptureFixture(choices: .success(makeChoices()))
        let model = CommunityCaptureModel(service: service)
        await model.loadChoices()
        model.body = "Preserve me"
        model.selectedDestinationID = "not-supplied-by-daemon"

        await model.submit()

        #expect(!model.canSubmit)
        #expect(model.body == "Preserve me")
        #expect(await service.requests.isEmpty)
    }

    @MainActor
    @Test("daemon failure preserves the draft and a retry can succeed")
    func failureThenRetry() async {
        let receipt = CommunityCaptureReceipt(
            recordID: UUID(uuidString: "22222222-2222-4222-8222-222222222222")!,
            effectivePolicy: makeChoices().defaultPolicy
        )
        let service = CaptureFixture(
            choices: .success(makeChoices()),
            outcomes: [.failed(reason: "daemon-restarting"), .applied(receipt)]
        )
        let model = CommunityCaptureModel(service: service)
        await model.loadChoices()
        model.subject = "Retry subject"
        model.body = "Retry body"

        await model.submit()
        #expect(model.subject == "Retry subject")
        #expect(model.body == "Retry body")
        #expect(model.outcome == .failed(reason: "daemon-restarting"))

        await model.submit()
        #expect(model.subject.isEmpty)
        #expect(model.body.isEmpty)
        #expect(model.outcome == .applied(receipt))
        #expect(await service.requests.count == 2)
        let requests = await service.requests
        #expect(requests[0].requestID == requests[1].requestID)
    }

    @MainActor
    @Test("an explicit refusal releases the idempotency key for a corrected request")
    func refusalStartsNewCorrectedRequest() async {
        let receipt = CommunityCaptureReceipt(
            recordID: UUID(uuidString: "33333333-3333-4333-8333-333333333333")!,
            effectivePolicy: makeChoices().defaultPolicy
        )
        let service = CaptureFixture(
            choices: .success(makeChoices()),
            outcomes: [
                .refused(field: .content, reason: "subject-required"),
                .applied(receipt),
            ]
        )
        let model = CommunityCaptureModel(service: service)
        await model.loadChoices()
        model.body = "Draft body"

        await model.submit()
        model.subject = "Corrected subject"
        await model.submit()

        let requests = await service.requests
        #expect(requests.count == 2)
        #expect(requests[0].requestID != requests[1].requestID)
        #expect(model.outcome == .applied(receipt))
    }

    @MainActor
    @Test("placement and sensitivity expose labels, values, and consequences")
    func accessibilityVocabulary() async {
        let model = CommunityCaptureModel(service: CaptureFixture(choices: .success(makeChoices())))
        await model.loadChoices()

        #expect(!model.selectedDestinationAccessibilityValue.isEmpty)
        #expect(!model.selectedDestinationAccessibilityHint.isEmpty)
        for sensitivity in CommunityCaptureSensitivity.allCases {
            model.sensitivity = sensitivity
            #expect(!model.sensitivityAccessibilityValue.isEmpty)
            #expect(!model.sensitivityAccessibilityHint.isEmpty)
        }
    }
}
