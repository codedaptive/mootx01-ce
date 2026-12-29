import Foundation
import Testing
import ConvergenceKit

@Suite("SyncWireJSON exact timestamp scanning")
struct SyncWireJSONTests {
    /// Pins that a timestamp box nested in an `array` box takes the same exact-text rule as a top-level one.
    @Test func decodeJudgesTimestampNestedInArray() throws {
        let accepted = try SyncWireJSON.decode(
            SyncValueBox.self,
            from: Data(#"{"kind":"array","payload":[{"kind":"timestamp","payload":1e3}]}"#.utf8)
        )
        if case .array(let items) = accepted.payload, items.count == 1,
           case .timestamp(let date) = items[0].payload {
            #expect(date.timeIntervalSince1970 == 1000)
        } else {
            Issue.record("Expected an array holding one timestamp, got \(accepted.payload)")
        }
        expectTimestampRefusal(
            #"{"kind":"array","payload":[{"kind":"timestamp","payload":1000.5}]}"#,
            containing: "timestamp seconds must be an integer"
        )
        expectTimestampRefusal(
            #"{"kind":"array","payload":[{"kind":"timestamp","payload":4503599627370497.5}]}"#,
            containing: "timestamp seconds must be an integer"
        )
    }

    /// Pins that an inexact payload placed before `kind` is still refused.
    @Test func decodeRefusesInexactPayloadBeforeKind() {
        expectTimestampRefusal(
            #"{"payload":4503599627370497.5,"kind":"timestamp"}"#,
            containing: "timestamp seconds must be an integer"
        )
    }

    /// Pins that unicode-escaped `kind` and `payload` keys and an escaped `timestamp` tag are still judged.
    @Test func escapedKeysAndKindAreJudged() throws {
        // The backslash is built at run time so no tool can decode the escapes in this source.
        let backslash = String(UnicodeScalar(UInt8(92)))
        let kindKey = "\(backslash)u006bind"           // "kind" with its k escaped
        let timestampTag = "\(backslash)u0074imestamp" // "timestamp" with its t escaped
        let payloadKey = "\(backslash)u0070ayload"     // "payload" with its p escaped
        for input in [
            #"{"\#(kindKey)":"timestamp","payload":4503599627370497.5}"#,
            #"{"kind":"\#(timestampTag)","payload":4503599627370497.5}"#,
            #"{"kind":"timestamp","\#(payloadKey)":4503599627370497.5}"#,
        ] {
            expectTimestampRefusal(input, containing: "timestamp seconds must be an integer")
        }
        let allEscaped = #"{"\#(kindKey)":"\#(timestampTag)","\#(payloadKey)":1e3}"#
        let decoded = try SyncWireJSON.decode(SyncValueBox.self, from: Data(allEscaped.utf8))
        if case .timestamp(let date) = decoded.payload {
            #expect(date.timeIntervalSince1970 == 1000)
        } else {
            Issue.record("Expected a timestamp, got \(decoded.payload)")
        }
    }

    @Test func canonicalIntegersPreserveEveryOtherByte() throws {
        let input = #" { "items" : [{"payload":1e3, "kind":"timestamp"}, {"kind":"timestamp","payload":-0.0}], "note":"1e3 and -0.0", "n":1.50 } "#
        let expected = #" { "items" : [{"payload":1000, "kind":"timestamp"}, {"kind":"timestamp","payload":0}], "note":"1e3 and -0.0", "n":1.50 } "#
        let output = try SyncWireJSON.canonicalizeTimestampPayloads(Data(input.utf8))
        #expect(output == Data(expected.utf8))
    }

    @Test func fractionalFloatPayloadIsUntouched() throws {
        let input = Data(#"{"kind":"float","payload":4503599627370497.5}"#.utf8)
        #expect(try SyncWireJSON.canonicalizeTimestampPayloads(input) == input)
    }

    @Test func allStringEscapesAndSurrogatePairsArePreserved() throws {
        let input = Data(#"{"😀":"\"\\\/\b\f\n\r\t","é😀":{"kind":"timestamp","payload":1e3}}"#.utf8)
        let expected = Data(#"{"😀":"\"\\\/\b\f\n\r\t","é😀":{"kind":"timestamp","payload":1000}}"#.utf8)
        #expect(try SyncWireJSON.canonicalizeTimestampPayloads(input) == expected)
    }

    @Test func everyDuplicatePayloadIsJudged() {
        expectTimestampRefusal(
            #"{"payload":4503599627370497.5,"payload":1000,"kind":"timestamp"}"#,
            containing: "timestamp seconds must be an integer"
        )
    }

    @Test func anyTimestampKindMemberTriggersJudgment() {
        expectTimestampRefusal(
            #"{"kind":"timestamp","payload":1.5,"kind":"float"}"#,
            containing: "timestamp seconds must be an integer"
        )
    }

    @Test func nonNumberTimestampKeepsDecoderTypeError() throws {
        let input = Data(#"{"kind":"timestamp","payload":"1000"}"#.utf8)
        #expect(try SyncWireJSON.canonicalizeTimestampPayloads(input) == input)
        do {
            _ = try SyncWireJSON.decode(SyncValueBox.self, from: input)
            Issue.record("A string timestamp payload must keep its type error")
        } catch DecodingError.typeMismatch {
            // The scanner leaves non-number payloads for Codable's type check.
        }
    }

    @Test(arguments: [
        "", "{} {}", "[1,]", "{\"kind\":\"timestamp\",}",
        "{\"kind\" \"timestamp\"}", "{\"payload\":01}", "[+1]",
        "[1.]", "[1e]", "[1e+]", "[tru]", "[false null]",
        #"{"x":"\q"}"#, #"{"x":"\uD800"}"#,
        #"{"x":"\uDC00"}"#, #"{"x":"\uD800A"}"#,
        "{\"x\":\"\n\"}", "{\"x\":\"unterminated}", "[{}"
    ])
    func malformedJSONIsRefused(_ input: String) {
        do {
            _ = try SyncWireJSON.canonicalizeTimestampPayloads(Data(input.utf8))
            Issue.record("Malformed JSON was accepted: \(input)")
        } catch DecodingError.dataCorrupted(let context) {
            #expect(context.codingPath.isEmpty)
        } catch {
            Issue.record("Expected DecodingError.dataCorrupted, got \(error)")
        }
    }

    @Test func invalidUTF8IsRefused() {
        #expect(throws: DecodingError.self) {
            try SyncWireJSON.canonicalizeTimestampPayloads(Data([0x22, 0xFF, 0x22]))
        }
    }

    @Test func deeplyNestedJSONUsesExplicitFrames() throws {
        let input = Data((String(repeating: "[", count: 2048) + "null" + String(repeating: "]", count: 2048)).utf8)
        #expect(try SyncWireJSON.canonicalizeTimestampPayloads(input) == input)
    }

    private func expectTimestampRefusal(_ input: String, containing message: String) {
        do {
            _ = try SyncWireJSON.decode(SyncValueBox.self, from: Data(input.utf8))
            Issue.record("Timestamp must be refused: \(input)")
        } catch DecodingError.dataCorrupted(let context) {
            #expect(context.codingPath.isEmpty)
            #expect(context.debugDescription.contains(message))
        } catch {
            Issue.record("Expected DecodingError.dataCorrupted, got \(error)")
        }
    }
}
