import Testing
@testable import MootManager

@Suite struct EstateReasonCodesTests {
    @Test(arguments: ["action-refused", "authority-insufficient", "daemon-blocked", "estate-corrupt", "estate-incompatible", "estate-key-missing", "estate-missing", "format-unsupported", "migration-interrupted", "migration-required", "operation-cancelled", "posture-mismatch", "unexpected-failure"])
    func allowedCodesSurvive(code: String) {
        #expect(EstateReasonCodes.filter(code) == code)
    }

    @Test(arguments: ["", "some-new-code", "DAEMON-BLOCKED", "daemon_blocked"])
    func unknownCodesAreFiltered(code: String) {
        #expect(EstateReasonCodes.filter(code) == "unknown")
    }
}
