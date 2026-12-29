// Review-family conformance through the built daemon and authenticated HTTP.
import Testing
import Foundation
import AriaMCP
import MootDaemonProvider
import Mootx01TestSupport
@testable import MootCommunityContractSupport

@Suite(.sharedContractDaemon)
struct MootCommunityContractValidationTests: ContractTestContext {
    // MARK: - Review family (10 of the 14 fixture cases, live)

    // slow: end-to-end product validation (live estate, FDC build)
    @Test func reviewFamily() async throws {
        try requireValidDigest()
        let binary = try binary

        try ContractDaemonHarness.withDaemon(binary: binary) { harness, session in
            // Seed estate for review session generation.
            _ = try? harness.call(
                method: "moot_community_estate_create",
                arguments: ["name": "Review Test"],
                session: &session
            )

            // Case 1: review-dashboard-all-modes
            let dashboard = try harness.call(method: "moot_community_review_dashboard", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_review_dashboard", args: [:], response: dashboard) {
                Issue.record("review-dashboard-all-modes: \(err)")
            }

            // Case 2: review-session-ordered-with-duplicate
            let sessionArgs: [String: Any] = ["kind": "morning"]
            let reviewSession = try harness.call(method: "moot_community_review_session", arguments: sessionArgs, session: &session)
            if let err = validate(method: "moot_community_review_session", args: sessionArgs, response: reviewSession) {
                Issue.record("review-session-ordered-with-duplicate: \(err)")
            }

            // Extract sessionID for apply/reverse/complete calls.
            let sessionID: String
            if let s = reviewSession["session"] as? [String: Any],
               let id = s["id"] as? String {
                sessionID = id
            } else {
                // Session might be blocked — continue with sentinel ID.
                sessionID = "40000000-0000-0000-0000-000000000003"
            }

            // Extract actionID from the session (if available).
            let actionID: String
            if let s = reviewSession["session"] as? [String: Any],
               let actions = s["actions"] as? [[String: Any]],
               let first = actions.first,
               let id = first["id"] as? String {
                actionID = id
            } else {
                actionID = "40000000-0000-0000-0000-000000000006"
            }

            // Case 3: review-apply-success
            let applyArgs: [String: Any] = ["actionID": actionID, "sessionID": sessionID]
            let apply = try harness.call(method: "moot_community_review_apply", arguments: applyArgs, session: &session)
            if let err = validate(method: "moot_community_review_apply", args: applyArgs, response: apply) {
                Issue.record("review-apply-success: \(err)")
            }

            // Case 4: review-apply-exact-retry
            // Same action+session → alreadyApplied.
            let retry = try harness.call(method: "moot_community_review_apply", arguments: applyArgs, session: &session)
            if let err = validate(method: "moot_community_review_apply", args: applyArgs, response: retry) {
                Issue.record("review-apply-exact-retry: \(err)")
            }

            // Case 5: review-stale-session
            // Unknown sessionID → staleSession.
            let staleArgs: [String: Any] = ["actionID": actionID, "sessionID": "40000000-0000-0000-0000-00000000000b"]
            let stale = try harness.call(method: "moot_community_review_apply", arguments: staleArgs, session: &session)
            if let err = validate(method: "moot_community_review_apply", args: staleArgs, response: stale) {
                Issue.record("review-stale-session: \(err)")
            }

            // Case 6: review-action-conflict
            // A second different action with the same session after the first was applied
            // may return conflict or staleSession depending on coordinator state.
            let conflictArgs: [String: Any] = ["actionID": "40000000-0000-0000-0000-000000000099", "sessionID": sessionID]
            let conflict = try harness.call(method: "moot_community_review_apply", arguments: conflictArgs, session: &session)
            if let err = validate(method: "moot_community_review_apply", args: conflictArgs, response: conflict) {
                Issue.record("review-action-conflict: \(err)")
            }

            // Case 7: review-reversal-success
            let reverseArgs: [String: Any] = ["actionID": actionID, "sessionID": sessionID]
            let reversal = try harness.call(method: "moot_community_review_reverse", arguments: reverseArgs, session: &session)
            if let err = validate(method: "moot_community_review_reverse", args: reverseArgs, response: reversal) {
                Issue.record("review-reversal-success: \(err)")
            }

            // Case 8: review-duplicate-resolution
            let dupArgs: [String: Any] = [
                "groupID": "40000000-0000-0000-0000-000000000007",
                "choiceID": "40000000-0000-0000-0000-00000000000a",
                "sessionID": sessionID,
            ]
            let dupRes = try harness.call(method: "moot_community_review_resolve_duplicate", arguments: dupArgs, session: &session)
            if let err = validate(method: "moot_community_review_resolve_duplicate", args: dupArgs, response: dupRes) {
                Issue.record("review-duplicate-resolution: \(err)")
            }

            // Case 9: review-complete-receipt
            let completeArgs: [String: Any] = ["sessionID": sessionID]
            let complete = try harness.call(method: "moot_community_review_complete", arguments: completeArgs, session: &session)
            if let err = validate(method: "moot_community_review_complete", args: completeArgs, response: complete) {
                Issue.record("review-complete-receipt: \(err)")
            }

            // Case 10: review-interrupted-session-blocked
            // With a real coordinator the daemon returns a session or blocked for a
            // reason other than daemon-blocked.  Any valid ReviewSessionOutcome shape
            // passes the contract check.
            let eodArgs: [String: Any] = ["kind": "endOfDay"]
            let eod = try harness.call(method: "moot_community_review_session", arguments: eodArgs, session: &session)
            if let err = validate(method: "moot_community_review_session", args: eodArgs, response: eod) {
                Issue.record("review-interrupted-session-blocked: \(err)")
            }
        }
    }

}
