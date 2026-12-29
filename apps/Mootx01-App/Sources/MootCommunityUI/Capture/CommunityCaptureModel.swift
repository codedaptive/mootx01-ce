import Foundation
import Observation

@MainActor
@Observable
public final class CommunityCaptureModel {
    public var subject = ""
    public var body = ""
    public var selectedDestinationID: String?
    public var sensitivity: CommunityCaptureSensitivity = .normal
    public var exportEligible = false
    public var lanEligible = false
    public private(set) var choices: CommunityCaptureChoices?
    public private(set) var outcome: CommunityCaptureOutcome?
    public private(set) var isLoading = false
    public private(set) var isSubmitting = false
    private let service: any CommunityCaptureServicing
    private var hasInitializedPolicy = false
    private var pendingRequestID: UUID?

    public init(service: any CommunityCaptureServicing) {
        self.service = service
    }

    public var selectedDestination: CommunityCaptureDestination? {
        choices?.destinations.first { $0.id == selectedDestinationID }
    }

    public var selectedDestinationAccessibilityValue: String {
        selectedDestination?.title ?? String(localized: "No destination selected")
    }

    public var selectedDestinationAccessibilityHint: String {
        selectedDestination?.detail
            ?? String(localized: "Choose a destination supplied by the resident daemon.")
    }

    public var sensitivityAccessibilityValue: String {
        sensitivity.accessibilityLabel
    }

    public var sensitivityAccessibilityHint: String {
        sensitivity.accessibilityConsequence
    }

    public var canSubmit: Bool {
        !isSubmitting
            && selectedDestination != nil
            && choices?.sensitivities.contains(sensitivity) == true
            && !body.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    public var policyNeedsReview: Bool {
        guard let choices else { return false }
        return selectedDestination == nil || !choices.sensitivities.contains(sensitivity)
    }

    public func loadChoices() async {
        guard !isLoading else { return }
        isLoading = true
        switch await service.choices() {
        case .success(let supplied):
            let priorDestinationID = selectedDestinationID
            let priorSensitivity = sensitivity
            choices = supplied
            if hasInitializedPolicy {
                let destinationRemainsValid = supplied.destinations.contains {
                    $0.id == priorDestinationID
                }
                selectedDestinationID = destinationRemainsValid ? priorDestinationID : nil
                sensitivity = priorSensitivity
            } else {
                selectedDestinationID = supplied.defaultPolicy.destination.id
                sensitivity = supplied.defaultPolicy.sensitivity
                exportEligible = supplied.defaultPolicy.exportEligible
                lanEligible = supplied.defaultPolicy.lanEligible
                hasInitializedPolicy = true
            }
            outcome = nil
        case .failure:
            choices = nil
            outcome = .failed(reason: "daemon-unavailable")
        }
        isLoading = false
    }

    public func submit() async {
        guard canSubmit, let destination = selectedDestination else { return }
        isSubmitting = true
        let requestID = pendingRequestID ?? UUID()
        pendingRequestID = requestID
        let request = CommunityCaptureRequest(
            requestID: requestID,
            subject: subject,
            body: body,
            policy: CommunityCapturePolicy(
                destination: destination,
                sensitivity: sensitivity,
                exportEligible: exportEligible,
                lanEligible: lanEligible
            )
        )
        let result = await service.capture(request)
        outcome = result
        switch result {
        case .applied:
            pendingRequestID = nil
            subject = ""
            body = ""
        case .refused:
            // The daemon proved that no capture was applied. A corrected
            // request is a new attempt and receives a new idempotency key.
            pendingRequestID = nil
        case .failed:
            // Delivery may be uncertain. Preserve the request identity so the
            // daemon can recognize an exact retry where its contract supports
            // that check; this does not claim that every capture is exactly-once.
            break
        }
        isSubmitting = false
    }
}
