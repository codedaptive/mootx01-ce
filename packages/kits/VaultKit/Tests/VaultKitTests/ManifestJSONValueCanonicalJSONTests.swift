import Testing
@testable import VaultKit

@Suite("ManifestJSONValue.canonicalJSON")
struct ManifestJSONValueCanonicalJSONTests {
    @Test func controlEscapes() {
        let u = "\\u"
        #expect(ManifestJSONValue.string("\u{08}\u{0C}\r\u{1F}").canonicalJSON == "\"\\b\\f\\r\(u)001f\"")
    }

    @Test func nestedValuesAreCompact() {
        let value = ManifestJSONValue.object([
            "nested": .object(["array": .array([.null, .bool(true), .bool(false)])])
        ])
        #expect(value.canonicalJSON == #"{"nested":{"array":[null,true,false]}}"#)
    }

    @Test func numberTextIsVerbatim() {
        #expect(ManifestJSONValue.array([.number("7.0"), .number("1e2")]).canonicalJSON == "[7.0,1e2]")
    }

    @Test func keysSortByUTF8Bytes() {
        let value = ManifestJSONValue.object([
            "\u{1F600}": .number("5"), "z": .number("3"), "a": .number("1"),
            "\u{FF5E}": .number("4"), "b": .number("2"),
            "e\u{0301}": .number("6"), "f": .number("7")
        ])
        #expect(value.canonicalJSON == "{\"a\":1,\"b\":2,\"e\u{0301}\":6,\"f\":7,\"z\":3,\"\u{FF5E}\":4,\"\u{1F600}\":5}")
    }
}
