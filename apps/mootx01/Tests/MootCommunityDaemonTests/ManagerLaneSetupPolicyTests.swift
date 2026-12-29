import Testing
@testable import MootCommunityDaemon

@Suite struct ManagerLaneSetupPolicyTests {
    @Test func windowLength() { #expect(ManagerLaneSetupPolicy.windowSeconds == 300) }
    @Test func codeLength() { #expect(ManagerLaneSetupPolicy.codeLength == 10) }
    @Test func alphabet() {
        #expect(ManagerLaneSetupPolicy.codeAlphabet == "0123456789ABCDEFGHJKMNPQRSTVWXYZ")
    }
    @Test func wrongCodeLimit() { #expect(ManagerLaneSetupPolicy.maxWrongCodes == 5) }
}
