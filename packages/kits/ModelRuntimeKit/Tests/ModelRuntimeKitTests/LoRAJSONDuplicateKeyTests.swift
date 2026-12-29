// codechi:test zut
import Foundation
import ModelRuntimeKit
import Testing

struct LoRAJSONDuplicateKeyTests {
    private static let cases: [(String, String?)] = [
        (#"{"":1,"":2}"#, ""),
        (#"{"a":1,"b":[{"a":2},{"a":3}]}"#, nil),
        (#"{"a":1,"b":[{"x":1,"x":2}],"a":3}"#, "x"),
        (#"[{"a" : 1,"\u0061":2}]"#, "a"),
        (#"{"a\"b":0,"a\u0022b":[]}"#, "a\"b"),
        (#"{"a\\":1,"a\u005c":null}"#, "a\\"),
        (#"{"\ud834\udd1e":true,"𝄞":false}"#, "𝄞"),
        (#"{"x":"\"x\": 5, { }", "y":"x"}"#, nil),
        (#"{"k":1,"k":2"#, nil), (#"{"k":1,"k":2,}"#, nil),
        (#"{"k":1,"k":2} trailing"#, nil), ("not JSON", nil),
    ]

    @Test(arguments: cases)
    func first(json: String, expected: String?) {
        #expect(JSONDuplicateKey.first(in: Data(json.utf8)) == expected)
    }
}
