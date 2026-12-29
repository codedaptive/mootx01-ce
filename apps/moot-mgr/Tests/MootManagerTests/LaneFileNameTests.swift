import Foundation
import Testing
@testable import MootManager

@Suite struct LaneFileNameTests {
    @Test(arguments: ["notes.json", ".hidden", "a b", String(repeating: "a", count: 255)])
    func acceptsValidNames(_ name: String) {
        #expect(LaneFileName.isValid(name))
    }

    @Test(arguments: ["", ".", "..", "a/b", "a\\b", "a\0b", String(repeating: "a", count: 256), String(repeating: "é", count: 128)])
    func rejectsInvalidNames(_ name: String) {
        #expect(!LaneFileName.isValid(name))
    }
}
