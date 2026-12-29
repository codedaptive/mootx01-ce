import Foundation
import Testing
@testable import MootManager

@Suite struct LaneEnvelopeStateTests {
    @Test func emptyObjectIsEnvelopeOnly() {
        #expect(LaneEnvelopeState.isEmpty(Data("{}".utf8)))
    }
    @Test(arguments: [#"{"outcome":"applied"}"#, #"{"extra":1}"#, "[]", "null", "bad", ""])
    func anythingElseIsNot(_ state: String) {
        #expect(!LaneEnvelopeState.isEmpty(Data(state.utf8)))
    }
}
