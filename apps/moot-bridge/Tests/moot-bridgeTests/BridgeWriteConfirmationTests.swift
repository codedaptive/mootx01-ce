import Foundation
import Testing
@testable import moot_bridge

// BridgeWriteConfirmationTests.swift — the shared write-confirmation vectors W1-W15
// (SPEC § 5 B-6, write confirmation).
//
// `BridgeServer.confirmsWrite(_:format:)` decides whether a secondary backend's reply
// to a mirrored write proves the write was stored. The bridge reads the reply with that
// backend's own `resultFormat`, after the reply has passed the failure checks: it parses
// as JSON, has no JSON-RPC `error`, and has no `result.isError`.
//
// The names and inputs are the shared vectors in rust/tests/write_confirmation.rs. The
// Swift port asserts the same names with the same inputs, so a vector that changes in
// one port must change in the other.
//
// The reply argument is `Data`: the raw JSON-RPC line the secondary's transport returned,
// which is the value `handleToolCall` holds at the mirror point. Each reply is built with
// JSONSerialization, so the encoder escapes the quotes and newlines inside a text item and
// no vector is hand-escaped.
//
// These tests call `BridgeServer.confirmsWrite` directly to check the stored-write
// evidence required by each backend's result format.

@Suite("BridgeServer.confirmsWrite (B-6 W1-W15)")
struct BridgeWriteConfirmationTests {

    // MARK: - Fixtures

    /// The mootx01 result shape.
    private static let mootText = ResultFormat.mootText

    /// The MemPalace-style result shape. `idKey` is nil when the server returns no stable
    /// id. `contentKey` is not read by write confirmation, so it is fixed here.
    private static func jsonObjects(idKey: String?) -> ResultFormat {
        .jsonObjects(idKey: idKey, contentKey: "text")
    }

    /// A full JSON-RPC reply whose `result.content` is `content`, as the bytes a transport
    /// returns for one line.
    private static func reply(content: [[String: Any]]) throws -> Data {
        let envelope: [String: Any] = [
            "jsonrpc": "2.0",
            "id": 1,
            "result": ["content": content],
        ]
        return try JSONSerialization.data(withJSONObject: envelope, options: [.sortedKeys])
    }

    /// A full JSON-RPC reply carrying one text item.
    private static func textReply(_ text: String) throws -> Data {
        try reply(content: [["type": "text", "text": text]])
    }

    /// Asserts the verdict for one shared vector. `vector` is the W-number, so a failure
    /// names its row in the shared table.
    private static func expectVerdict(
        _ vector: String,
        _ reply: Data,
        _ format: ResultFormat,
        expected: Bool,
        sourceLocation: SourceLocation = #_sourceLocation
    ) {
        let actual = BridgeServer.confirmsWrite(reply, format: format)
        #expect(actual == expected,
                "\(vector): confirmsWrite must return \(expected), got \(actual)",
                sourceLocation: sourceLocation)
    }

    // MARK: - mootText: `filed memory <UUID>` (W1-W7)

    /// W1: a lowercase UUID after `filed memory ` confirms.
    @Test("w01_moot_text_lowercase_uuid_confirms")
    func w01MootTextLowercaseUUIDConfirms() throws {
        let reply = try Self.textReply("filed memory 0f8fad5b-d9cb-469f-a165-70867728950e")
        Self.expectVerdict("W1", reply, Self.mootText, expected: true)
    }

    /// W2: uppercase hex is accepted, and text after the 36 UUID characters is not read.
    @Test("w02_moot_text_uppercase_uuid_with_trailing_note_confirms")
    func w02MootTextUppercaseUUIDWithTrailingNoteConfirms() throws {
        let reply = try Self.textReply("filed memory 0F8FAD5B-D9CB-469F-A165-70867728950E\nnote: x")
        Self.expectVerdict("W2", reply, Self.mootText, expected: true)
    }

    /// W3: a prefix that is not a UUID fails.
    @Test("w03_moot_text_non_uuid_fails")
    func w03MootTextNonUUIDFails() throws {
        let reply = try Self.textReply("filed memory not-a-uuid")
        Self.expectVerdict("W3", reply, Self.mootText, expected: false)
    }

    /// W4: the prefix is exact and lowercase, so `Filed memory` fails.
    @Test("w04_moot_text_capitalised_prefix_fails")
    func w04MootTextCapitalisedPrefixFails() throws {
        let reply = try Self.textReply("Filed memory 0f8fad5b-d9cb-469f-a165-70867728950e")
        Self.expectVerdict("W4", reply, Self.mootText, expected: false)
    }

    /// W5: a UUID one character short (35 characters) fails.
    @Test("w05_moot_text_uuid_one_character_short_fails")
    func w05MootTextUUIDOneCharacterShortFails() throws {
        let reply = try Self.textReply("filed memory 0f8fad5b-d9cb-469f-a165-70867728950")
        Self.expectVerdict("W5", reply, Self.mootText, expected: false)
    }

    /// W6: a reply with no text item fails. Here `content` is an empty array.
    @Test("w06_moot_text_empty_content_fails")
    func w06MootTextEmptyContentFails() throws {
        let reply = try Self.reply(content: [])
        Self.expectVerdict("W6", reply, Self.mootText, expected: false)
    }

    /// W7: only the first TEXT item is read, so a leading image item is skipped and the
    /// text item after it is the one that confirms.
    @Test("w07_moot_text_first_text_item_is_the_one_read")
    func w07MootTextFirstTextItemIsTheOneRead() throws {
        let reply = try Self.reply(content: [
            ["type": "image", "data": "x"],
            ["type": "text", "text": "filed memory 0f8fad5b-d9cb-469f-a165-70867728950e"],
        ])
        Self.expectVerdict("W7", reply, Self.mootText, expected: true)
    }

    // MARK: - jsonObjects: the text parses as a JSON object (W8-W15)

    /// W8: the text is a JSON object and `drawer_id` holds a non-empty string.
    @Test("w08_json_objects_id_key_present_confirms")
    func w08JSONObjectsIdKeyPresentConfirms() throws {
        let reply = try Self.textReply(#"{"success":true,"drawer_id":"x"}"#)
        Self.expectVerdict("W8", reply, Self.jsonObjects(idKey: "drawer_id"), expected: true)
    }

    /// W9: a failure object with no `drawer_id` fails, even though it is a JSON object.
    @Test("w09_json_objects_success_false_without_id_fails")
    func w09JSONObjectsSuccessFalseWithoutIdFails() throws {
        let reply = try Self.textReply(#"{"success":false,"error":"e"}"#)
        Self.expectVerdict("W9", reply, Self.jsonObjects(idKey: "drawer_id"), expected: false)
    }

    /// W10: MemPalace's "no palace" failure carries no `drawer_id`, so it fails.
    @Test("w10_json_objects_no_palace_error_fails")
    func w10JSONObjectsNoPalaceErrorFails() throws {
        let reply = try Self.textReply(#"{"error":"No palace found"}"#)
        Self.expectVerdict("W10", reply, Self.jsonObjects(idKey: "drawer_id"), expected: false)
    }

    /// W11: text that does not parse as JSON fails.
    @Test("w11_json_objects_non_json_text_fails")
    func w11JSONObjectsNonJSONTextFails() throws {
        let reply = try Self.textReply("not json")
        Self.expectVerdict("W11", reply, Self.jsonObjects(idKey: "drawer_id"), expected: false)
    }

    /// W12: an empty `drawer_id` string is not a non-empty id, so it fails.
    @Test("w12_json_objects_empty_id_fails")
    func w12JSONObjectsEmptyIdFails() throws {
        let reply = try Self.textReply(#"{"drawer_id":""}"#)
        Self.expectVerdict("W12", reply, Self.jsonObjects(idKey: "drawer_id"), expected: false)
    }

    /// W13: with no `idKey`, any JSON object confirms by parsing alone.
    @Test("w13_json_objects_without_id_key_any_object_confirms")
    func w13JSONObjectsWithoutIdKeyAnyObjectConfirms() throws {
        let reply = try Self.textReply(#"{"anything":1}"#)
        Self.expectVerdict("W13", reply, Self.jsonObjects(idKey: nil), expected: true)
    }

    /// W14: with no `idKey`, a JSON array is not an object, so it fails.
    @Test("w14_json_objects_without_id_key_array_fails")
    func w14JSONObjectsWithoutIdKeyArrayFails() throws {
        let reply = try Self.textReply("[1,2]")
        Self.expectVerdict("W14", reply, Self.jsonObjects(idKey: nil), expected: false)
    }

    /// W15: a pretty-printed multi-line object parses the same as a compact one.
    @Test("w15_json_objects_pretty_multiline_confirms")
    func w15JSONObjectsPrettyMultilineConfirms() throws {
        let reply = try Self.textReply("{\n  \"success\": true,\n  \"drawer_id\": \"d1\"\n}")
        Self.expectVerdict("W15", reply, Self.jsonObjects(idKey: "drawer_id"), expected: true)
    }
}
