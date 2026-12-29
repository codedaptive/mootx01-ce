// Kept over 150 lines: one suite's tests of each feature adapter decoding and refusing daemon wire values; test files here are split only past 300 lines.
import AriaMCPWire
import Foundation
import MootCommunityGateway
@testable import MootCommunityUI
import Testing

extension DaemonCommunityFeaturePortTests {

    @Test("review dashboard is decoded from the authenticated daemon caller")
    func reviewDashboardWire() async {
        let sessionID = UUID(uuidString: "11111111-1111-1111-1111-111111111111")!
        let caller = FeatureCallerFixture(responses: [
            "moot_community_review_dashboard": .object([
                "modes": .array([
                    .object(["kind": .string("morning"), "status": .string("due")]),
                    .object([
                        "kind": .string("endOfDay"),
                        "status": .string("inProgress"),
                        "sessionID": .string(sessionID.uuidString),
                    ]),
                    .object([
                        "kind": .string("weekly"),
                        "status": .string("blocked"),
                        "reason": .string("weekly-window-closed"),
                    ]),
                ]),
            ]),
        ])
        let box = CommunityFeatureCallerBox()
        await box.attach(caller)

        let dashboard = await DaemonReviewCenterPort(callerBox: box).loadDashboard()

        #expect(dashboard.modeStates[.morning] == .due)
        #expect(dashboard.modeStates[.endOfDay] == .inProgress(sessionID: sessionID))
        #expect(dashboard.modeStates[.weekly] == .blocked(reason: "weekly-window-closed"))
    }

    @Test("review adapter refuses a session returned for another requested mode")
    func reviewSessionKindMustMatchRequest() async {
        let caller = FeatureCallerFixture(responses: [
            "moot_community_review_session": .object([
                "outcome": .string("session"),
                "skippedCount": .integer(0),
                "session": .object([
                    "id": .string("11111111-1111-4111-8111-111111111111"),
                    "kind": .string("weekly"),
                    "generatedAt": .string("2026-08-21T14:30:00Z"),
                    "sourceEstateState": .string("estate-state-1"),
                    "sections": .array([]),
                    "actions": .array([]),
                    "duplicateGroups": .array([]),
                    "completionStatus": .object(["state": .string("inProgress")]),
                ]),
            ]),
        ])
        let box = CommunityFeatureCallerBox()
        await box.attach(caller)

        let result = await DaemonReviewCenterPort(callerBox: box).loadSession(kind: .morning)

        #expect(result == .blocked(reason: "session-kind-mismatch"))
    }

    @Test("review adapter refuses a completion receipt for another session")
    func reviewCompletionReceiptMustMatchRequest() async {
        let requestedID = UUID(uuidString: "11111111-1111-4111-8111-111111111111")!
        let caller = FeatureCallerFixture(responses: [
            "moot_community_review_complete": .object([
                "outcome": .string("completed"),
                "receipt": .object([
                    "sessionID": .string("22222222-2222-4222-8222-222222222222"),
                    "completedAt": .string("2026-08-21T14:30:00Z"),
                    "summary": .string("wrong session"),
                ]),
            ]),
        ])
        let box = CommunityFeatureCallerBox()
        await box.attach(caller)

        let result = await DaemonReviewCenterPort(callerBox: box).completeSession(requestedID)

        #expect(result == .failed("session-identity-mismatch"))
    }

    @Test("Obsidian and LAN states preserve daemon-supplied wire values")
    func settingsWire() async {
        let caller = FeatureCallerFixture(responses: [
            "moot_community_obsidian_status": .object([
                "state": .string("synchronizing"),
                "pendingCount": .integer(3),
                "totalCount": .integer(11),
                "checkpointAt": .string("2026-08-21T14:30:00Z"),
                "recordCount": .integer(47),
            ]),
            "moot_community_lan_status": .object([
                "state": .string("active"),
                "endpoint": .string("http://192.0.2.44:4242"),
                "authentication": .string("expired"),
            ]),
        ])
        let box = CommunityFeatureCallerBox()
        await box.attach(caller)

        let obsidianPort = DaemonObsidianSyncPort(callerBox: box)
        let obsidian = await obsidianPort.loadStatus()
        let checkpoint = await obsidianPort.loadLastCheckpoint()
        let lan = await DaemonLANControlPort(callerBox: box).loadServingStatus()

        #expect(obsidian == .synchronizing(
            progress: ObsidianSyncProgress(pendingCount: 3, totalCount: 11)
        ))
        #expect(checkpoint == ObsidianCheckpoint(
            timestamp: Date(timeIntervalSince1970: 1_787_322_600),
            recordCount: 47
        ))
        #expect(lan == .active(
            endpoint: "http://192.0.2.44:4242",
            authState: .expired
        ))
    }

    @Test("LAN policy read refuses unavailable, malformed, and negative counts")
    func lanPolicyReadFailsClosed() async {
        let unavailableBox = CommunityFeatureCallerBox()
        let unavailable = await DaemonLANControlPort(callerBox: unavailableBox).loadServingPolicy()
        #expect(unavailable == .blocked(reason: "daemon-unavailable"))

        let malformedCaller = FeatureCallerFixture(responses: [
            "moot_community_lan_policy": .object([
                "eligibleCount": .integer(-1),
                "ineligibleCount": .integer(4),
                "policyDescription": .string("invalid"),
            ]),
        ])
        let malformedBox = CommunityFeatureCallerBox()
        await malformedBox.attach(malformedCaller)
        let malformed = await DaemonLANControlPort(callerBox: malformedBox).loadServingPolicy()
        #expect(malformed == .failed(reason: "malformed-daemon-response"))
    }

    @Test("transfer job status preserves stable identity and terminal counts")
    func transferJobWire() async {
        let caller = FeatureCallerFixture(responses: [
            "moot_community_transfer_job_status": .object([
                "outcome": .string("status"),
                "jobID": .string("job-stable-1"),
                "jobState": .object([
                    "state": .string("completed"),
                    "counts": .object([
                        "transferred": .integer(8),
                        "skipped": .integer(1),
                        "conflicted": .integer(2),
                        "excluded": .integer(3),
                        "failed": .integer(4),
                    ]),
                    "receipt": .string("receipt-stable-1"),
                ]),
            ]),
        ])
        let box = CommunityFeatureCallerBox()
        await box.attach(caller)
        let jobID = TransferJobID(id: "job-stable-1")

        let outcome = await DaemonTransferPort(callerBox: box).loadJobStatus(jobID: jobID)

        #expect(outcome == .status(
            jobID: jobID,
            state: .completed(
                counts: TransferCounts(
                    transferred: 8,
                    skipped: 1,
                    conflicted: 2,
                    excluded: 3,
                    failed: 4
                ),
                receipt: "receipt-stable-1"
            )
        ))
    }

    @Test("detaching the authenticated caller makes every adapter fail closed")
    func detachFailsClosed() async {
        let caller = FeatureCallerFixture(responses: [:])
        let box = CommunityFeatureCallerBox()
        await box.attach(caller)
        await box.attach(nil)

        let review = await DaemonReviewCenterPort(callerBox: box).loadDashboard()
        let obsidian = await DaemonObsidianSyncPort(callerBox: box).loadStatus()
        let lan = await DaemonLANControlPort(callerBox: box).loadServingStatus()
        let lifecycle = await DaemonCommunityEstateLifecycleService(callerBox: box).inspect()
        let transfer = await DaemonTransferPort(callerBox: box).loadJobStatus(
            jobID: TransferJobID(id: "job-1")
        )

        #expect(review.modeStates.values.allSatisfy {
            if case .blocked = $0 { return true }
            return false
        })
        #expect(obsidian == .blocked(reason: "daemon-unavailable-or-malformed"))
        #expect(lan == .blocked(reason: "daemon-unavailable-or-malformed"))
        #expect(lifecycle == .blocked(reason: "daemon-unavailable-or-malformed"))
        #expect(transfer == .failed(reason: "daemon-unavailable-or-malformed"))
    }
}
