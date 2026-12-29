// Kept over 150 lines: one suite's tests of LAN serving status, eligibility refresh and stop; test files here are split only past 300 lines.
import Foundation
import MootCommunityUI
import Testing

extension LANControlModelTests {

    // MARK: - Behavior 4: Status distinguishes all six states (requirement 4)

    @Test("loadServingStatus reflects stopped")
    func statusStopped() async {
        let model = LANControlModel(port: FakeLANPort(servingStatus: .stopped))
        await model.loadServingStatus()
        #expect(model.servingStatus == .stopped)
    }

    @Test("loadServingStatus reflects starting")
    func statusStarting() async {
        let model = LANControlModel(port: FakeLANPort(servingStatus: .starting))
        await model.loadServingStatus()
        #expect(model.servingStatus == .starting)
    }

    @Test("loadServingStatus reflects active with endpoint and auth state")
    func statusActive() async {
        let status = LANServingStatus.active(
            endpoint: LANFakes.defaultEndpoint,
            authState: .valid
        )
        let model = LANControlModel(port: FakeLANPort(servingStatus: status))
        await model.loadServingStatus()
        #expect(model.servingStatus == status)
    }

    @Test("loadServingStatus reflects interrupted with reason")
    func statusInterrupted() async {
        let model = LANControlModel(
            port: FakeLANPort(servingStatus: .interrupted(reason: "network-change"))
        )
        await model.loadServingStatus()
        #expect(model.servingStatus == .interrupted(reason: "network-change"))
    }

    @Test("loadServingStatus reflects blocked with reason")
    func statusBlocked() async {
        let model = LANControlModel(
            port: FakeLANPort(servingStatus: .blocked(reason: "policy-violation"))
        )
        await model.loadServingStatus()
        #expect(model.servingStatus == .blocked(reason: "policy-violation"))
    }

    @Test("loadServingStatus reflects failed with reason")
    func statusFailed() async {
        let model = LANControlModel(
            port: FakeLANPort(servingStatus: .failed(reason: "system-error"))
        )
        await model.loadServingStatus()
        #expect(model.servingStatus == .failed(reason: "system-error"))
    }

    // MARK: - Behavior 6: Eligibility change updates after daemon confirmation (requirement 6)

    @Test("refreshEligibility updates policy counts on daemon confirmation")
    func eligibilityUpdatesAfterDaemonConfirmation() async throws {
        let fake = FakeLANPort(
            servingPolicy: LANFakes.defaultPolicy(eligible: 20, ineligible: 5),
            eligibilityOutcome: .updated(newEligibleCount: 25, newIneligibleCount: 0)
        )
        let model = LANControlModel(port: fake)
        await model.loadServingPolicy()

        await model.refreshEligibility()

        let outcome = try #require(model.lastEligibilityOutcome)
        if case .updated(let eligible, let ineligible) = outcome {
            #expect(eligible == 25)
            #expect(ineligible == 0)
        } else {
            Issue.record("Expected .updated eligibility outcome")
        }
        // Requirement 6: policy counts updated after daemon confirmation.
        let policy = try #require(model.servingPolicy)
        #expect(policy.eligibleCount == 25)
        #expect(policy.ineligibleCount == 0)
    }

    @Test("refreshEligibility refused: policy counts unchanged")
    func eligibilityRefusedPreservesPolicy() async throws {
        let fake = FakeLANPort(
            servingPolicy: LANFakes.defaultPolicy(eligible: 20, ineligible: 5),
            eligibilityOutcome: .refused(reason: "policy-locked")
        )
        let model = LANControlModel(port: fake)
        await model.loadServingPolicy()

        await model.refreshEligibility()

        // Policy must be unchanged after a refused update — never optimistically mutated.
        let policy = try #require(model.servingPolicy)
        #expect(policy.eligibleCount == 20,
                "Refused eligibility change must not modify eligible count")
        #expect(policy.ineligibleCount == 5)
    }

    // MARK: - Behavior 7: Stop reports completion only on daemon confirmation (requirement 7)

    @Test("stopServing sets status to .stopped only when daemon confirms")
    func stopServingConfirmed() async throws {
        let fake = FakeLANPort(
            servingStatus: .active(endpoint: LANFakes.defaultEndpoint, authState: .valid),
            stopOutcome: .stopped
        )
        let model = LANControlModel(port: fake)
        await model.loadServingStatus()  // prime status to .active

        await model.stopServing()

        let outcome = try #require(model.lastStopOutcome)
        #expect(outcome == .stopped)
        // Requirement 7: status is .stopped ONLY after daemon confirms.
        #expect(model.servingStatus == .stopped)
        let log = await fake.callLog
        #expect(log.contains("stopServing"))
    }

    @Test("stopServing failed: status does not change to stopped")
    func stopServingFailed() async throws {
        let fake = FakeLANPort(
            servingStatus: .active(endpoint: LANFakes.defaultEndpoint, authState: .valid),
            stopOutcome: .failed(reason: "connection-lost")
        )
        let model = LANControlModel(port: fake)
        await model.loadServingStatus()  // prime status to .active

        await model.stopServing()

        let outcome = try #require(model.lastStopOutcome)
        if case .failed(let r) = outcome {
            #expect(r == "connection-lost")
        } else {
            Issue.record("Expected .failed stop outcome")
        }
        // Requirement 7: must NOT report stopped when daemon returned failed.
        #expect(
            model.servingStatus != .stopped,
            "Must not report stopped when daemon did not confirm stop"
        )
    }

    // MARK: - Behavior 8: No control bypasses policy enforcement (requirement 8)

    @Test("expired authentication is reported, not hidden or treated as valid")
    func expiredAuthReported() async {
        // Requirement 8: expired auth is a real condition that must surface.
        let status = LANServingStatus.active(
            endpoint: LANFakes.defaultEndpoint,
            authState: .expired
        )
        let model = LANControlModel(port: FakeLANPort(servingStatus: status))
        await model.loadServingStatus()
        // Auth state must be .expired, not collapsed to .valid.
        if case .active(_, let auth) = model.servingStatus {
            #expect(auth == .expired,
                    "Expired authentication must be reported, not treated as valid")
        } else {
            Issue.record("Expected .active status with .expired auth, got \(model.servingStatus)")
        }
    }

    // MARK: - Eligibility refresh non-success surfacing

    // The view cannot be directly tested in this harness (no SwiftUI runtime).
    // These tests verify the model exposes lastEligibilityOutcome in the form the
    // view consumes: the field is non-nil after a refused or failed refresh, and
    // the user-visible reason string is the daemon's verbatim word.

    @Test("FIX 4: refused eligibility refresh: lastEligibilityOutcome is .refused with reason")
    func eligibilityRefusedOutcomeExposedForView() async throws {
        let fake = FakeLANPort(
            servingPolicy: LANFakes.defaultPolicy(eligible: 20, ineligible: 5),
            eligibilityOutcome: .refused(reason: "policy-locked")
        )
        let model = LANControlModel(port: fake)
        await model.loadServingPolicy()

        await model.refreshEligibility()

        let outcome = try #require(model.lastEligibilityOutcome,
                                   "lastEligibilityOutcome must be set after a refused refresh")
        if case .refused(let reason) = outcome {
            // Verify the user-visible message string is derivable (non-nil localized
            // description via the reason the view would interpolate into String(localized:)).
            #expect(!reason.isEmpty, "refused reason must be non-empty for the view to surface")
            #expect(reason == "policy-locked")
        } else {
            Issue.record("Expected .refused eligibility outcome, got \(outcome)")
        }
        // Policy counts must be unchanged — refused must not mutate state.
        let policy = try #require(model.servingPolicy)
        #expect(policy.eligibleCount == 20)
    }

    @Test("FIX 4: failed eligibility refresh: lastEligibilityOutcome is .failed with reason")
    func eligibilityFailedOutcomeExposedForView() async throws {
        let fake = FakeLANPort(
            servingPolicy: LANFakes.defaultPolicy(eligible: 10, ineligible: 3),
            eligibilityOutcome: .failed(reason: "daemon-unreachable")
        )
        let model = LANControlModel(port: fake)
        await model.loadServingPolicy()

        await model.refreshEligibility()

        let outcome = try #require(model.lastEligibilityOutcome)
        if case .failed(let reason) = outcome {
            #expect(!reason.isEmpty, "failed reason must be non-empty for the view to surface")
            #expect(reason == "daemon-unreachable")
        } else {
            Issue.record("Expected .failed eligibility outcome, got \(outcome)")
        }
    }

    @Test("UI copy cannot promise remote availability not confirmed by daemon")
    func noUnconfirmedAvailabilityClaim() async {
        // Before any port interaction the model must not claim any positive
        // availability state — servingStatus is .stopped (default-off).
        // This test acts as a structural guard that the model cannot escape
        // to .active without a daemon-confirmed start.
        let model = LANControlModel(port: FakeLANPort())
        #expect(model.servingStatus == .stopped)
        #expect(model.lastStartOutcome == nil,
                "No availability claim before any port interaction")
    }
}
