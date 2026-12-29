import Testing
@testable import MootManager

@Suite struct TransferReasonCodesTests {
    @Test(arguments: [("plan-stale", "plan-stale"), ("policy-refused", "policy-refused"), ("permission-revoked", "permission-revoked"), ("unexpected-failure", "unexpected-failure"), ("daemon-blocked", "daemon-blocked"), ("job-interrupted", "job-interrupted"), ("destination-exists", "destination-exists"), ("private text", "unknown"), ("encode-failed", "unknown")])
    func filtersReasons(_ input: String, _ expected: String) {
        #expect(TransferReasonCodes.filter(input) == expected)
    }
}
