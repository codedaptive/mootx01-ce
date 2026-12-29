import Foundation
import Testing
@testable import MootManager

@Suite struct LaneSingleFieldBodyTests {
    @Test func acceptsExactlyOneNonemptyString() {
        #expect(LaneSingleFieldBody.string(Data(#"{"name":"Home"}"#.utf8), key: "name") == "Home")
    }

    @Test(arguments: ["[]", "null", "bad", "{}", #"{"name":""}"#, #"{"name":7}"#, #"{"name":null}"#, #"{"other":"Home"}"#, #"{"name":"Home","extra":1}"#])
    func rejectsInvalidBodies(body: String) {
        #expect(LaneSingleFieldBody.string(Data(body.utf8), key: "name") == nil)
    }
}
