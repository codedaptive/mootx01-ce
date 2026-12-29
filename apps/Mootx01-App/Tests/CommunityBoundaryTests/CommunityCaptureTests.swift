// Kept over 150 lines: one suite's tests of Community capture placement and privacy; test files here are split only past 300 lines.
import Foundation
import MootCommunityUI
import Testing

@Suite("Community capture placement and privacy")
struct CommunityCaptureTests {
    private let destination = CommunityCaptureDestination(
        id: "personal/capture",
        title: "Personal / Capture",
        detail: "Private inbox"
    )

    @MainActor
    @Test("choices and defaults come only from the daemon")
    func daemonChoices() async {
        let choices = makeChoices()
        let model = CommunityCaptureModel(service: CaptureFixture(choices: .success(choices)))

        await model.loadChoices()
        #expect(model.choices == choices)
        #expect(model.selectedDestinationID == destination.id)
        #expect(model.sensitivity == .restricted)
        #expect(!model.exportEligible)
        #expect(!model.lanEligible)
    }

    @MainActor
    @Test("reconnect cannot silently widen an unsaved capture policy")
    func reconnectPreservesPrivacyPolicy() async {
        let service = CaptureFixture(choices: .success(makeChoices()))
        let model = CommunityCaptureModel(service: service)
        await model.loadChoices()
        model.body = "Unsaved private draft"
        model.sensitivity = .elevated
        model.exportEligible = false
        model.lanEligible = false

        let widerDefault = CommunityCaptureChoices(
            destinations: [destination],
            sensitivities: [.normal, .elevated, .restricted],
            defaultPolicy: CommunityCapturePolicy(
                destination: destination,
                sensitivity: .normal,
                exportEligible: true,
                lanEligible: true
            )
        )
        await service.setChoices(.success(widerDefault))

        await model.loadChoices()

        #expect(model.body == "Unsaved private draft")
        #expect(model.selectedDestinationID == destination.id)
        #expect(model.sensitivity == .elevated)
        #expect(!model.exportEligible)
        #expect(!model.lanEligible)
        #expect(!model.policyNeedsReview)
        #expect(model.canSubmit)
    }

    @MainActor
    @Test("removed daemon policy choices block capture until the user reviews replacements")
    func removedChoicesRequireReview() async {
        let service = CaptureFixture(choices: .success(makeChoices()))
        let model = CommunityCaptureModel(service: service)
        await model.loadChoices()
        model.body = "Unsaved restricted draft"

        let replacement = CommunityCaptureDestination(
            id: "archive/reference",
            title: "Archive / Reference",
            detail: "Long-term reference"
        )
        let replacementChoices = CommunityCaptureChoices(
            destinations: [replacement],
            sensitivities: [.normal],
            defaultPolicy: CommunityCapturePolicy(
                destination: replacement,
                sensitivity: .normal,
                exportEligible: true,
                lanEligible: true
            )
        )
        await service.setChoices(.success(replacementChoices))

        await model.loadChoices()

        #expect(model.body == "Unsaved restricted draft")
        #expect(model.selectedDestinationID == nil)
        #expect(model.sensitivity == .restricted)
        #expect(!model.exportEligible)
        #expect(!model.lanEligible)
        #expect(model.policyNeedsReview)
        #expect(!model.canSubmit)

        model.selectedDestinationID = replacement.id
        model.sensitivity = .normal
        #expect(model.canSubmit)
    }

    @MainActor
    @Test("success clears the draft only after the daemon returns its effective policy")
    func confirmedCaptureClearsDraft() async {
        let effective = CommunityCapturePolicy(
            destination: destination,
            sensitivity: .elevated,
            exportEligible: false,
            lanEligible: false
        )
        let receipt = CommunityCaptureReceipt(
            recordID: UUID(uuidString: "11111111-1111-4111-8111-111111111111")!,
            effectivePolicy: effective
        )
        let service = CaptureFixture(
            choices: .success(makeChoices()),
            outcome: .applied(receipt)
        )
        let model = CommunityCaptureModel(service: service)
        await model.loadChoices()
        model.subject = "Subject"
        model.body = "Draft body"

        await model.submit()

        #expect(model.subject.isEmpty)
        #expect(model.body.isEmpty)
        #expect(model.outcome == .applied(receipt))
        #expect(await service.requests.count == 1)
    }

    @MainActor
    @Test("every daemon-supported destination and privacy combination is forwarded unchanged")
    func supportedPolicyMatrix() async {
        let archive = CommunityCaptureDestination(
            id: "archive/reference",
            title: "Archive / Reference",
            detail: "Long-term reference"
        )
        let choices = CommunityCaptureChoices(
            destinations: [destination, archive],
            sensitivities: CommunityCaptureSensitivity.allCases,
            defaultPolicy: CommunityCapturePolicy(
                destination: destination,
                sensitivity: .normal,
                exportEligible: false,
                lanEligible: false
            )
        )
        let service = CaptureFixture(choices: .success(choices))
        let model = CommunityCaptureModel(service: service)
        await model.loadChoices()

        var expectedCount = 0
        for candidateDestination in choices.destinations {
            for sensitivity in choices.sensitivities {
                for exportEligible in [false, true] {
                    for lanEligible in [false, true] {
                        model.selectedDestinationID = candidateDestination.id
                        model.sensitivity = sensitivity
                        model.exportEligible = exportEligible
                        model.lanEligible = lanEligible
                        model.body = "Matrix capture"

                        await model.submit()
                        expectedCount += 1

                        let request = await service.requests.last
                        #expect(request?.policy == CommunityCapturePolicy(
                            destination: candidateDestination,
                            sensitivity: sensitivity,
                            exportEligible: exportEligible,
                            lanEligible: lanEligible
                        ))
                    }
                }
            }
        }
        #expect(await service.requests.count == expectedCount)
    }

    func makeChoices() -> CommunityCaptureChoices {
        let policy = CommunityCapturePolicy(
            destination: destination,
            sensitivity: .restricted,
            exportEligible: false,
            lanEligible: false
        )
        return CommunityCaptureChoices(
            destinations: [destination],
            sensitivities: [.normal, .elevated, .restricted],
            defaultPolicy: policy
        )
    }
}
