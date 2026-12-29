import Testing
@testable import MootManager

@Suite struct ReviewReasonCodesTests {
    @Test(arguments: ["action-conflict", "action-refused", "authority-insufficient", "daemon-blocked", "review-session-stale", "unexpected-failure", "ever-accepted", "above-unlock"])
    func allowedCodesSurvive(_ code: String) { #expect(ReviewReasonCodes.filter(code) == code) }
    @Test(arguments: ["new-code", "Secret drawer text"])
    func unknownIsFiltered(_ code: String) { #expect(ReviewReasonCodes.filter(code) == "unknown") }
}
