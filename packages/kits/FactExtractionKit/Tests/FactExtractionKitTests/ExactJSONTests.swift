@testable import FactExtractionKitProviders
import ModelRuntimeKit
import Testing

@Suite struct ExactJSONTests {
    @Test(arguments: [
        ("{\"\\ufeffa\":1}", [0xEF, 0xBB, 0xBF, 0x61] as [UInt8]?),
        ("{\"\u{FEFF}\\r\":1}", [0xEF, 0xBB, 0xBF, 0x0D]),
        ("{\"a\\u0300\":1}", [0x61, 0xCC, 0x80]),
        ("{\"\\u00e0\":1}", [0xC3, 0xA0]),
        ("{\"\\ud83d\\ude00\":1}", [0xF0, 0x9F, 0x98, 0x80]),
        (#"{"\"\\\/\b\f\n\r\t":1}"#, [0x22, 0x5C, 0x2F, 0x08, 0x0C, 0x0A, 0x0D, 0x09]),
        (#"{"\ud83d":1}"#, nil),
        (#"{"a":1,}"#, nil),
        (#"{"a":tru}"#, nil),
        (#"{"a":1} x"#, nil),
    ])
    func objectKey(json: String, expectedKey: [UInt8]?) throws {
        guard let expectedKey else {
            #expect(throws: RuntimeFailure.assetMismatch) { try ExactJSON.parse(Array(json.utf8)) }
            return
        }
        #expect(try ExactJSON.parse(Array(json.utf8)) == .object([.init(key: expectedKey, value: .scalar([0x31]))]))
    }

    @Test func nestedMembers() throws {
        let json = #"{"model": {"vocab": {"a": 0, "b": 1}, "merges": [["a", "b"], "a b"], "dropout": null}}"#
        let model = try #require(try ExactJSON.parse(Array(json.utf8)).member("model"))
        #expect(model.member("vocab") == .object([.init(key: [0x61], value: .scalar([0x30])), .init(key: [0x62], value: .scalar([0x31]))]))
        #expect(model.member("merges") == .array([.array([.string([0x61]), .string([0x62])]), .string([0x61, 0x20, 0x62])]))
        #expect(model.member("dropout") == .scalar(Array("null".utf8)))
        #expect(model.member("absent") == nil)
    }
}
