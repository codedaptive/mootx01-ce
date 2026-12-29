import Foundation
import Testing
@testable import MootManager

@Suite struct LaneStringFieldsBodyTests {
    @Test func acceptsExactNonemptyStrings() {
        #expect(LaneStringFieldsBody.strings(Data(#"{"actionID":"a","sessionID":"s"}"#.utf8), keys: ["actionID", "sessionID"]) == ["actionID":"a", "sessionID":"s"])
    }
    @Test(arguments: ["[]", "null", "bad", #"{"actionID":"a"}"#, #"{"actionID":"a","sessionID":"s","extra":"x"}"#, #"{"actionID":"a","sessionID":7}"#, #"{"actionID":"a","sessionID":""}"#])
    func rejectsInvalidBodies(_ body: String) {
        #expect(LaneStringFieldsBody.strings(Data(body.utf8), keys: ["actionID", "sessionID"]) == nil)
    }
}
