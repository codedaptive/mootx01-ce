import Testing
@testable import MootManager

@Suite struct LanReasonCodesTests {
    @Test(arguments: [("lan-authority-missing", "lan-authority-missing"), ("lan-policy-forbidden", "lan-policy-forbidden"), ("lan-network-unavailable", "lan-network-unavailable"), ("lan-credential-expired", "lan-credential-expired"), ("unexpected-failure", "unexpected-failure"), ("daemon-blocked", "daemon-blocked"), ("private text", "unknown"), ("encode-failed", "unknown")])
    func filtersReasons(_ input: String, _ expected: String) {
        #expect(LanReasonCodes.filter(input) == expected)
    }
}
