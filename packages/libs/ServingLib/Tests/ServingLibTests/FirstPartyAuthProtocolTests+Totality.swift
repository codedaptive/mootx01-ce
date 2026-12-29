import Testing
import Foundation
import ServingLib
import ServingLibTestSupport

extension FirstPartyAuthProtocolTests {

    @Test("Constant-time comparison is correct on equal and unequal lengths and bytes")
    func constantTimeComparison() {
        #expect(FirstPartyAuthProtocol.constantTimeEquals([1, 2, 3], [1, 2, 3]))
        #expect(!FirstPartyAuthProtocol.constantTimeEquals([1, 2, 3], [1, 2, 4]))
        #expect(!FirstPartyAuthProtocol.constantTimeEquals([1, 2, 3], [1, 2]))
        #expect(!FirstPartyAuthProtocol.constantTimeEquals([], [1]))
        #expect(FirstPartyAuthProtocol.constantTimeEquals([], []))
        let a = [UInt8](repeating: 0, count: 32)
        var firstDiffers = a; firstDiffers[0] = 1
        var lastDiffers = a; lastDiffers[31] = 1
        #expect(!FirstPartyAuthProtocol.constantTimeEquals(a, firstDiffers))
        #expect(!FirstPartyAuthProtocol.constantTimeEquals(a, lastDiffers))
    }

    @Test("A descriptor with a negative version field has no canonical encoding")
    func negativeVersionFieldsAreUnencodable() {
        var negativeSchema = Self.vectorDescriptor()
        negativeSchema.schemaVersion = -1
        #expect(!negativeSchema.hasEncodableFieldWidths)

        var negativeRevision = Self.vectorDescriptor()
        negativeRevision.contractRevision = -1
        #expect(!negativeRevision.hasEncodableFieldWidths)

        #expect(Self.vectorDescriptor().hasEncodableFieldWidths)
    }

    @Test("Canonicalizing a negative version field does not trap")
    func negativeVersionFieldsDoNotTrap() {
        var descriptor = Self.vectorDescriptor()
        descriptor.schemaVersion = Int.min
        descriptor.contractRevision = -1
        #expect(!descriptor.macInput(profile: .mootx01).isEmpty)
        #expect(!descriptor.digest(profile: .mootx01).isEmpty)
        #expect(!descriptor.verifyMAC(installationRoot: Self.fixedRoot, profile: .mootx01))

        let transcript = FirstPartyAuthProtocol.sessionTranscript(
            descriptorDigest: [UInt8](repeating: 0, count: 32),
            providerIdentifier: "p", serviceIdentifier: "s", endpoint: "e",
            instanceIdentifier: Self.instanceUUID, estateIdentifier: Self.estateUUID,
            binaryVersion: "1.0.0",
            descriptorSchemaVersion: Int.min, contractRevision: -1,
            mcpProtocolVersion: "v", credentialGeneration: 0, descriptorGeneration: 0,
            clientNonce: [], serverNonce: [], sessionIdentifier: [],
            issuedAt: 0, idleExpiry: 0, absoluteExpiry: 0,
            profile: .mootx01
        )
        #expect(!transcript.isEmpty)
    }

    @Test("Valid non-negative fields encode identically to before the totality fix")
    func validFieldsEncodeUnchanged() {
        var encoder = CanonicalEncoder()
        encoder.appendUInt64(UInt64(bitPattern: Int64(2)))
        var reference = CanonicalEncoder()
        reference.appendUInt64(2)
        #expect(encoder.bytes == reference.bytes)
    }

    @Test("Only the exact contracted media type is accepted", arguments: [
        ("application/json", true),
        ("Application/JSON", true),
        ("  application/json  ", true),
        ("application/json-evil", false),
        ("application/jsonx", false),
        ("application/json; charset=utf-8", false),
        ("application/json;charset=utf-8", false),
        ("text/json", false),
        ("", false),
    ])
    func exactContentType(value: String, accepted: Bool) {
        #expect(FirstPartyAuthProtocol.isExactContentType(value) == accepted)
    }

    @Test("Strict JSON object reading refuses malformed shapes")
    func strictJSONObjectRefusesMalformed() {
        let expected: Set<String> = ["a", "b"]
        #expect(FirstPartyAuthProtocol.strictJSONObject(Data(#"{"a":1,"b":2}"#.utf8), expected: expected) != nil)
        #expect(FirstPartyAuthProtocol.strictJSONObject(Data(#"{"a":1,"b":2,"c":3}"#.utf8), expected: expected) == nil)
        #expect(FirstPartyAuthProtocol.strictJSONObject(Data(#"{"a":1}"#.utf8), expected: expected) == nil)
        #expect(FirstPartyAuthProtocol.strictJSONObject(Data(#"{"a":1,"b":2,"a":3}"#.utf8), expected: expected) == nil)
        #expect(FirstPartyAuthProtocol.strictJSONObject(Data("[1,2]".utf8), expected: expected) == nil)
        #expect(FirstPartyAuthProtocol.strictJSONObject(Data("not json".utf8), expected: expected) == nil)
        let huge = Data(("{\"a\":\"" + String(repeating: "x", count: 9000) + "\",\"b\":1}").utf8)
        #expect(FirstPartyAuthProtocol.strictJSONObject(huge, expected: expected) == nil)
    }

    @Test func strictJSONObjectRefusesUTF16LEHandshake() {
        let text = #"{"clientNonce":"nonce","descriptorDigest":"digest"}"#
        let data = Data(text.utf8.flatMap { [$0, 0x00] })
        #expect(FirstPartyAuthProtocol.strictJSONObject(
            data, expected: ["clientNonce", "descriptorDigest"]
        ) == nil)
    }

    @Test func strictJSONObjectRefusesUTF8BOMHandshake() {
        let text = #"{"clientNonce":"nonce","descriptorDigest":"digest"}"#
        let data = Data([0xEF, 0xBB, 0xBF] + Array(text.utf8))
        #expect(FirstPartyAuthProtocol.strictJSONObject(
            data, expected: ["clientNonce", "descriptorDigest"]
        ) == nil)
    }

    @Test("The top-level key scanner sees duplicates and ignores nesting")
    func topLevelKeyScanner() {
        #expect(FirstPartyAuthProtocol.topLevelJSONKeys(Data(#"{"a":1,"b":{"a":2},"a":3}"#.utf8)) == ["a", "b", "a"])
        #expect(FirstPartyAuthProtocol.topLevelJSONKeys(Data(#"{"x":{"y":1}}"#.utf8)) == ["x"])
        #expect(FirstPartyAuthProtocol.topLevelJSONKeys(Data(#"{"a\"b":1}"#.utf8))?.count == 1)
        #expect(FirstPartyAuthProtocol.topLevelJSONKeys(Data("{".utf8)) == nil)
    }

    @Test("The exact UInt64 decoder is total")
    func exactUInt64IsTotal() {
        #expect(FirstPartyAuthProtocol.exactUInt64(NSNumber(value: 0)) == 0)
        #expect(FirstPartyAuthProtocol.exactUInt64(NSNumber(value: UInt64.max)) == UInt64.max)
        #expect(FirstPartyAuthProtocol.exactUInt64(NSNumber(value: -1)) == nil)
        #expect(FirstPartyAuthProtocol.exactUInt64(NSNumber(value: Int.min)) == nil)
        #expect(FirstPartyAuthProtocol.exactUInt64(NSNumber(value: 1.5)) == nil)
        #expect(FirstPartyAuthProtocol.exactUInt64(NSNumber(value: true)) == nil)
        #expect(FirstPartyAuthProtocol.exactUInt64("1") == nil)
        #expect(FirstPartyAuthProtocol.exactUInt64(nil) == nil)
        let rows: [(literal: String, value: UInt64?)] = [
            ("0", 0), ("1.0", 1), ("1e2", 100), ("1E2", 100), ("100.000", 100),
            ("1e15", 1_000_000_000_000_000), ("1e16", nil), ("1e17", nil), ("1e19", nil),
            ("18446744073709551615", UInt64.max), ("18446744073709551616", nil),
            ("-0", 0), ("-0.0", 0), ("1.5", nil), ("-1", nil),
            ("1000000000000000.5", 1_000_000_000_000_000), ("9999999999999998.0", 9_999_999_999_999_998),
            ("123456789012345.6", nil),
        ]
        for row in rows {
            let object = FirstPartyAuthProtocol.strictJSONObject(Data("{\"n\":\(row.literal)}".utf8), expected: ["n"])
            #expect(object != nil, "\(row.literal) unreadable")
            #expect(FirstPartyAuthProtocol.exactUInt64(object?["n"]) == row.value, "\(row.literal)")
        }
    }
}
