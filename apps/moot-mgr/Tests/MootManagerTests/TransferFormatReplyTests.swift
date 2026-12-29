// Tests TransferFormatReply, decoded from a TransferFormat object.
import Foundation
import Testing
@testable import MootManager

@Suite struct TransferFormatReplyTests {
    @Test(arguments: [(#"{"name":"MOOT JSON","recognized":true}"#, "MOOT JSON", true),
                      (#"{"name":"Unknown","recognized":false}"#, "Unknown", false),
                      (#"{"name":"moot json","recognized":true}"#, "unknown", true),
                      (#"{"name":"a record title","recognized":false}"#, "unknown", false)])
    func onlyTheDaemonsTwoNamesPass(input: String, name: String, recognized: Bool) throws {
        let value = try JSONDecoder().decode(TransferFormatReply.self, from: Data(input.utf8))
        #expect(value.name == name)
        #expect(value.recognized == recognized)
    }

    @Test(arguments: [#"{"name":"MOOT JSON"}"#, #"{"recognized":true}"#, #"{"name":7,"recognized":true}"#])
    func missingOrMistypedFieldFails(_ input: String) {
        #expect(throws: DecodingError.self) { try JSONDecoder().decode(TransferFormatReply.self, from: Data(input.utf8)) }
    }
}
