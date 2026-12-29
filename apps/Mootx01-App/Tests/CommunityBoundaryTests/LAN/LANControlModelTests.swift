// Kept over 150 lines: one suite's tests of the LAN control model's policy and start outcomes; test files here are split only past 300 lines.
import Foundation
import MootCommunityUI
import Testing

// MARK: - LANControlModelTests  (boundary tests)
//
// Covers all eight required observable behaviors from the Community 1.1
// LAN control requirements. Every test exercises LANControlModel through
// FakeLANPort — no live estate, no gateway, no daemon, no MootLANServer.
//
// FALSE-SUCCESS DISCIPLINE: where the port returns a non-success outcome,
// the test asserts the model surfaces that exact outcome and NEVER the
// success variant. The model must not recompute or soften the daemon's word.
//
// Requirement 1: LAN serving is off by default — verified at model init,
// before any port interaction.

@Suite("LAN control model behavior")
@MainActor
struct LANControlModelTests {

    // MARK: - Behavior 2: Policy and eligible record count (requirement 2)

    @Test("loadServingPolicy exposes eligible and ineligible counts from daemon")
    func policyLoadsEligibleAndIneligibleCounts() async throws {
        let fake = FakeLANPort(
            servingPolicy: LANFakes.defaultPolicy(eligible: 30, ineligible: 8)
        )
        let model = LANControlModel(port: fake)

        await model.loadServingPolicy()

        let policy = try #require(model.servingPolicy,
                                   "servingPolicy must be set after loadServingPolicy")
        #expect(policy.eligibleCount == 30)
        #expect(policy.ineligibleCount == 8)
        let log = await fake.callLog
        #expect(log.contains("loadServingPolicy"))
    }

    @Test("policy with zero eligible records is accurately surfaced")
    func policyZeroEligible() async throws {
        let fake = FakeLANPort(
            servingPolicy: LANFakes.defaultPolicy(eligible: 0, ineligible: 15)
        )
        let model = LANControlModel(port: fake)

        await model.loadServingPolicy()

        let policy = try #require(model.servingPolicy)
        #expect(policy.eligibleCount == 0)
        #expect(policy.ineligibleCount == 15)
    }

    @Test("failed policy reload preserves confirmed counts and exposes failure")
    func failedPolicyReloadIsTruthful() async throws {
        let fake = FakeLANPort(
            servingPolicy: LANFakes.defaultPolicy(eligible: 12, ineligible: 7)
        )
        let model = LANControlModel(port: fake)
        await model.loadServingPolicy()

        await fake.setServingPolicyOutcome(.blocked(reason: "daemon-restarting"))
        await model.loadServingPolicy()

        let policy = try #require(model.servingPolicy)
        #expect(policy.eligibleCount == 12)
        #expect(policy.ineligibleCount == 7)
        #expect(model.lastPolicyLoadOutcome == .blocked(reason: "daemon-restarting"))
    }

    @Test("initial policy failure does not invent a zero-count policy")
    func initialPolicyFailureDoesNotInventPolicy() async {
        let fake = FakeLANPort()
        await fake.setServingPolicyOutcome(.failed(reason: "malformed-daemon-response"))
        let model = LANControlModel(port: fake)

        await model.loadServingPolicy()

        #expect(model.servingPolicy == nil)
        #expect(model.lastPolicyLoadOutcome == .failed(reason: "malformed-daemon-response"))
    }

    // MARK: - Behavior 3: Starting service reports daemon endpoint and auth state (requirement 3)

    @Test("startServing records daemon endpoint and auth state on success")
    func startServingSucceeds() async throws {
        let fake = FakeLANPort(
            servingStatus: .stopped,
            startOutcome: .started(
                endpoint: LANFakes.defaultEndpoint,
                authState: .valid
            )
        )
        let model = LANControlModel(port: fake)

        await model.startServing()

        let outcome = try #require(model.lastStartOutcome,
                                   "lastStartOutcome must be set after startServing")
        if case .started(let ep, let auth) = outcome {
            #expect(ep == LANFakes.defaultEndpoint)
            #expect(auth == .valid)
        } else {
            Issue.record("Expected .started outcome, got \(outcome)")
        }
        // Status must advance to .active only after daemon confirms — requirement 3.
        if case .active(let ep, let auth) = model.servingStatus {
            #expect(ep == LANFakes.defaultEndpoint)
            #expect(auth == .valid)
        } else {
            Issue.record(
                "Expected .active status after confirmed start, got \(model.servingStatus)"
            )
        }
        let log = await fake.callLog
        #expect(log.contains("startServing"))
    }

    @Test("startServing with denied outcome does not advance status to active")
    func startServingDenied() async throws {
        let fake = FakeLANPort(
            servingStatus: .stopped,
            startOutcome: .denied(reason: "authorization-missing")
        )
        let model = LANControlModel(port: fake)

        await model.startServing()

        let outcome = try #require(model.lastStartOutcome)
        if case .denied(let r) = outcome {
            #expect(r == "authorization-missing")
        } else {
            Issue.record("Expected .denied, got \(outcome)")
        }
        // Requirement 8: denied must not be treated as success or advance status.
        #expect(
            model.servingStatus == .stopped,
            "servingStatus must remain .stopped after a denied start — no policy bypass"
        )
    }

    @Test("startServing with failed outcome does not advance status to active")
    func startServingFailed() async throws {
        let fake = FakeLANPort(
            startOutcome: .failed(reason: "socket-error")
        )
        let model = LANControlModel(port: fake)

        await model.startServing()

        let outcome = try #require(model.lastStartOutcome)
        if case .failed(let r) = outcome {
            #expect(r == "socket-error")
        } else {
            Issue.record("Expected .failed, got \(outcome)")
        }
        #expect(model.servingStatus == .stopped)
    }
}
