import Testing
@testable import VaultKit

@Suite("Signature key")
struct SignatureKeyTests {
    // Collision pairs, distinct encodings: rows 1-2 join equal with U+001F, rows 3-4 concatenate equal.
    @Test(arguments: [
        (["a\u{1F}b", "c", "d", "e"], "3:a\u{1F}b1:c1:d1:e"),
        (["a", "b\u{1F}c", "d", "e"], "1:a3:b\u{1F}c1:d1:e"),
        (["ab", "c"], "2:ab1:c"),
        (["a", "bc"], "1:a2:bc"),
        (["10charsxx!"], "10:10charsxx!"),
    ])
    func encodesEachPartAsByteLengthColonText(parts: [String], expected: String) {
        #expect(signatureKey(parts) == expected)
    }

    @Test(arguments: [(["", "", "", ""], "0:0:0:0:"), ([], "")])
    func emptyParts(parts: [String], expected: String) {
        #expect(signatureKey(parts) == expected)
    }

    @Test(arguments: [(["\u{E9}"], "2:\u{E9}"), (["e\u{301}"], "3:e\u{301}"), (["🦘"], "4:🦘")])
    func nonAsciiUsesByteLength(parts: [String], expected: String) {
        #expect(signatureKey(parts) == expected)
    }

    @Test func nfcAndNfdDiffer() {
        let nfc = signatureKey(["\u{E9}"])
        let nfd = signatureKey(["e\u{301}"])
        #expect(nfc != nfd)
        #expect(Array(signatureKey(["\u{212B}"]).utf8) == [0x33, 0x3A, 0xE2, 0x84, 0xAB])
        #expect(Array(signatureKey(["A\u{30A}"]).utf8) == [0x33, 0x3A, 0x41, 0xCC, 0x8A])
    }
}
