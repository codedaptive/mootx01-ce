import Foundation
import Testing
@testable import MootCommunityDaemon

#if canImport(CommonCrypto)
@Suite("ManagerLane KDF")
struct ManagerLaneKDFTests {
    @Test func normalizeUsesNFC() {
        #expect(ManagerLaneKDF.normalize("e\u{301}") == Data([0xc3, 0xa9]))
    }
}
#endif
