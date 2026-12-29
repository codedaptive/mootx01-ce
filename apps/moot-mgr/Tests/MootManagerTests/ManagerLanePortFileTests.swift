import Foundation
import Testing
@testable import MootManager

@Suite
struct ManagerLanePortFileTests {
    @Test func maximumIs16Bytes() {
        #expect(ManagerLanePortFile.maximumBytes == 16)
    }

    @Test(arguments: [
        ("8080", UInt16(8080)),
        ("8080\n", UInt16(8080)),
        ("0000000000008080", UInt16(8080))
    ])
    func validPorts(example: (String, UInt16)) {
        #expect(ManagerLanePortFile.port(from: Data(example.0.utf8)) == example.1)
    }

    @Test(arguments: ["0", "", "80a", "65536", "00000000000008080"])
    func invalidPorts(text: String) {
        #expect(ManagerLanePortFile.port(from: Data(text.utf8)) == nil)
    }
}
