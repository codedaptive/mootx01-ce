import Testing
@testable import MootCommunityDaemon

@Suite struct ManagerLaneConstantTimeTests {
    @Test func equalBytes() { #expect(ManagerLaneConstantTime.equal([0, 42, 255], [0, 42, 255])) }
    @Test func unequalBytes() {
        #expect(!ManagerLaneConstantTime.equal([0, 42, 255], [1, 42, 255]))
        #expect(!ManagerLaneConstantTime.equal([0, 42, 255], [0, 42, 254]))
    }
    @Test func differentLengths() {
        #expect(!ManagerLaneConstantTime.equal([1, 2], [1, 2, 3]))
        #expect(!ManagerLaneConstantTime.equal([1, 2, 3], [1, 2]))
    }
    @Test func emptyInputs() {
        #expect(ManagerLaneConstantTime.equal([UInt8](), [UInt8]()))
        #expect(!ManagerLaneConstantTime.equal([UInt8](), [0]))
    }
}
