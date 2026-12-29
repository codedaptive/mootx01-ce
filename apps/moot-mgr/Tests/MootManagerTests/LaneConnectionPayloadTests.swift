import Foundation
import Testing
@testable import MootManager

@Suite struct LaneConnectionPayloadTests {
    private func json(_ status: ManagerLaneKeepAliveStatus) throws -> [String: Any] {
        try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(LaneConnectionPayload(status))) as? [String: Any])
    }

    @Test func notCheckedOmitsNilFields() throws {
        let result = try json(ManagerLaneKeepAliveStatus(outcome: nil, checkedAt: nil, automatic: true))
        #expect(Set(result.keys) == Set(["state", "automatic"]))
        #expect(result["state"] as? String == "not_checked")
        #expect(result["automatic"] as? Bool == true)
    }

    @Test func connectedAtEpochUsesMillisecondsUTC() throws {
        let result = try json(ManagerLaneKeepAliveStatus(outcome: .connected, checkedAt: Date(timeIntervalSince1970: 0), automatic: true))
        #expect(result["state"] as? String == "connected")
        #expect(result["checkedAt"] as? String == "1970-01-01T00:00:00.000Z")
        #expect(result["error"] == nil)
        #expect(result["retryAfterSeconds"] == nil)
    }

    @Test func throttleIncludesRetry() throws {
        let result = try json(ManagerLaneKeepAliveStatus(outcome: .failed(.throttled(retryAfterSeconds: 30)), checkedAt: nil, automatic: true))
        #expect(result["state"] as? String == "refused")
        #expect(result["error"] as? String == "throttled")
        #expect(result["retryAfterSeconds"] as? Int == 30)
    }

    @Test func unverifiedReportsAutomaticFalse() throws {
        let result = try json(ManagerLaneKeepAliveStatus(outcome: .failed(.daemonNotVerified), checkedAt: nil, automatic: false))
        #expect(result["state"] as? String == "refused")
        #expect(result["error"] as? String == "daemon_not_verified")
        #expect(result["automatic"] as? Bool == false)
    }

    @Test func knownDaemonRefusalCodeIsPreserved() throws {
        let result = try json(ManagerLaneKeepAliveStatus(outcome: .failed(.refused(status: 401, code: "exchange_invalid")), checkedAt: nil, automatic: true))
        #expect(result["error"] as? String == "exchange_invalid")
    }

    @Test func unknownDaemonRefusalCodeIsRedacted() throws {
        let result = try json(ManagerLaneKeepAliveStatus(outcome: .failed(.refused(status: 400, code: "visit_example_com_now")), checkedAt: nil, automatic: true))
        #expect(result["error"] as? String == "refused")
    }

    @Test func missingDaemonRefusalCodeIsRefused() throws {
        let result = try json(ManagerLaneKeepAliveStatus(outcome: .failed(.refused(status: 400, code: nil)), checkedAt: nil, automatic: true))
        #expect(result["error"] as? String == "refused")
    }

    @Test(arguments: [
        ("lane_not_running", "lane_not_running"), ("lane_unreachable", "lane_unreachable"),
        ("password_too_short", "password_too_short"), ("password_not_set", "password_not_set"),
        ("unauthorized", "unauthorized"), ("setup_refused", "setup_refused"),
        ("throttled", "throttled"), ("busy", "busy"), ("unavailable", "unavailable"),
        ("bad_response", "bad_response"), ("weak_verifier", "weak_verifier"),
        ("daemon_not_verified", "daemon_not_verified"), ("credential_stale", "credential_stale"),
        ("refused", "refused"), ("bad_request", "bad_request"),
        ("exchange_invalid", "exchange_invalid"), ("token_required", "token_required"),
        ("token_invalid", "token_invalid"), ("bad_verifier", "bad_verifier"),
        ("not_in_scope", "not_in_scope"), ("forbidden_origin", "forbidden_origin"),
        ("misdirected_request", "misdirected_request"), ("payload_too_large", "payload_too_large"),
        ("not_found", "not_found"), ("method_not_allowed", "method_not_allowed")
    ])
    func allowedDaemonRefusalCodesArePreserved(example: (String, String)) throws {
        let result = try json(ManagerLaneKeepAliveStatus(outcome: .failed(.refused(status: 400, code: example.0)), checkedAt: nil, automatic: true))
        #expect(result["error"] as? String == example.1)
    }
}
