// DisplayEscapeTests.swift
//
// Text read from an estate file (table names, index names, schema objects)
// reaches error messages and logs. Control characters and bidi controls in it
// can break a line or reorder what a reader sees, so the display form escapes
// them. R-67: a list joined into display text quotes each entry, so a space or
// `=` inside a name cannot read as a second entry. These tests check the
// escape and the quoting; the errors that carry the escaped text are in
// EscapedErrorTextTests.swift. Default lane: unfenced.

import Foundation
import Testing
import EstateEncryption

private typealias Migrator = EstateEncryptionMigrator

/// The display escape. One test per vector, so a failure names its input.
@Suite("Display escape")
struct DisplayEscapeTests {
    @Test(arguments: [
        ("\u{0000}", true), ("\u{001F}", true), (" ", false),
        ("\u{007E}", false), ("\u{007F}", true), ("\u{009F}", true),
        ("\u{00A0}", false), ("\u{061B}", false), ("\u{061C}", true),
        ("\u{061D}", false), ("\u{200D}", false), ("\u{200E}", true),
        ("\u{200F}", true), ("\u{2010}", false), ("\u{2027}", false),
        ("\u{2028}", true), ("\u{2029}", true), ("\u{202A}", true),
        ("\u{202E}", true), ("\u{202F}", false), ("\u{2065}", false),
        ("\u{2066}", true), ("\u{2069}", true), ("\u{206A}", false),
        ("\\", false),
    ] as [(Unicode.Scalar, Bool)])
    func isEscapedInDisplayPublicPath(_ vector: (Unicode.Scalar, Bool)) {
        #expect(Migrator.isEscapedInDisplay(vector.0) == vector.1)
    }

    @Test func plainTableNameIsUnchanged() {
        #expect(Migrator.escapedForDisplay("plain_table") == "plain_table")
    }

    @Test func emptyTextIsEmpty() {
        #expect(Migrator.escapedForDisplay("") == "")
    }

    /// A backslash doubles, so the escape is injective: a literal backslash
    /// followed by `u{...}` cannot be confused with an escaped control.
    @Test func backslashIsDoubled() {
        #expect(Migrator.escapedForDisplay("a\\b") == "a\\\\b")
    }

    /// ESC (U+001B) begins a terminal control sequence, so it must never reach
    /// a terminal raw.
    @Test func escapeCharacterBecomesACodePointEscape() {
        #expect(Migrator.escapedForDisplay("x\u{1B}[31my") == "x\\u{001B}[31my")
    }

    @Test func nulBecomesACodePointEscape() {
        #expect(Migrator.escapedForDisplay("\u{0}") == "\\u{0000}")
    }

    /// Tab, line feed and carriage return are escaped like any other C0
    /// control, so a name cannot span lines in a log.
    @Test func tabLineFeedAndCarriageReturnBecomeCodePointEscapes() {
        #expect(Migrator.escapedForDisplay("\t\n\r") == "\\u{0009}\\u{000A}\\u{000D}")
    }

    /// The C0 block ends at U+001F; U+0020 (space) is copied unchanged.
    @Test func unitSeparatorIsEscapedAndSpaceIsNot() {
        #expect(Migrator.escapedForDisplay("\u{1F}\u{20}") == "\\u{001F} ")
    }

    /// U+007F (DEL) and the C1 block, U+0080 to U+009F, are escaped.
    /// U+007E (tilde) and U+00A0 (no-break space) sit outside the set.
    @Test func delAndC1ControlsAreEscapedButTildeAndNoBreakSpaceAreNot() {
        #expect(Migrator.escapedForDisplay("\u{7E}\u{7F}\u{80}\u{9F}\u{A0}")
            == "~\\u{007F}\\u{0080}\\u{009F}\u{A0}")
    }

    /// U+061C (Arabic letter mark) is a bidi control. Its neighbours U+061B
    /// and U+061D are ordinary Arabic punctuation and are not escaped.
    @Test func arabicLetterMarkIsEscapedAndItsNeighboursAreNot() {
        #expect(Migrator.escapedForDisplay("\u{61B}\u{61C}\u{61D}")
            == "\u{61B}\\u{061C}\u{61D}")
    }

    /// U+200E and U+200F (left-to-right and right-to-left marks) reorder
    /// display text, so they are escaped. U+200D (zero width joiner) and
    /// U+2010 (hyphen) are outside the set.
    @Test func directionalMarksAreEscapedAndTheJoinerAndHyphenAreNot() {
        #expect(Migrator.escapedForDisplay("\u{200D}\u{200E}\u{200F}\u{2010}")
            == "\u{200D}\\u{200E}\\u{200F}\u{2010}")
    }

    /// U+2028 and U+2029 are the Unicode line and paragraph separators. They
    /// break a line exactly as `\n` does, so they are escaped too. U+202A to
    /// U+202E are bidi embeddings and overrides. U+2027 and U+202F are outside
    /// the set.
    @Test func lineAndParagraphSeparatorsAndBidiEmbeddingsAreEscaped() {
        #expect(Migrator.escapedForDisplay("\u{2027}\u{2028}\u{2029}\u{202A}\u{202E}\u{202F}")
            == "\u{2027}\\u{2028}\\u{2029}\\u{202A}\\u{202E}\u{202F}")
    }

    /// U+2066 to U+2069 are bidi isolates. U+2065 (unassigned) and U+206A
    /// (inhibit symmetric swapping) are outside the set.
    @Test func bidiIsolatesAreEscapedAndTheirNeighboursAreNot() {
        #expect(Migrator.escapedForDisplay("\u{2065}\u{2066}\u{2069}\u{206A}")
            == "\u{2065}\\u{2066}\\u{2069}\u{206A}")
    }

    /// Printable non-ASCII text, including an emoji, is copied unchanged. The
    /// accent is precomposed (NFC). Swift `==` compares canonical equivalence,
    /// so the UTF-8 bytes are compared too.
    @Test func nonASCIIPrintableTextIsUnchanged() {
        let text = "caf\u{E9} \u{1F998}"
        let escaped = Migrator.escapedForDisplay(text)
        #expect(escaped == text)
        #expect(Array(escaped.utf8) == Array(text.utf8))
    }

    /// Escaping works on scalars and copies every other scalar as it is. A
    /// decomposed accent (U+0301 after `e`) must come back as the same two
    /// scalars, not as a recomposed `é`.
    @Test func decomposedCombiningMarkIsCopiedByteForByte() {
        let text = "cafe\u{301} \u{1F998}"
        let escaped = Migrator.escapedForDisplay(text)
        #expect(escaped == text)
        #expect(Array(escaped.utf8) == Array(text.utf8))
    }

    /// The eight characters `\u{001B}` typed literally are not an ESC. Only the
    /// backslash is escaped, by doubling; the rest is copied.
    @Test func escapeSequenceTextIsDoublyEscaped() {
        #expect(Migrator.escapedForDisplay("\\u{001B}") == "\\\\u{001B}")
    }

    /// R-67: `quotedForDisplay` wraps the escaped text in `"` and replaces each
    /// `"` it holds with `\"`, so a list of quoted entries has one reading. The
    /// vectors are the contract's table, one row each; a failure names its
    /// input. The last row has a backslash and a quote, so both escapes apply
    /// and the output is six characters: `"`, `\`, `\`, `\`, `"`, `"`. Swift `==`
    /// compares canonical equivalence, so each row also compares the UTF-8 bytes.
    @Test func quotedForDisplayMatchesEveryContractVector() {
        let vectors: [(input: String, expected: String)] = [
            ("a", "\"a\""),
            ("", "\"\""),
            ("a=1 b", "\"a=1 b\""),
            ("say \"hi\"", "\"say \\\"hi\\\"\""),
            ("back\\slash", "\"back\\\\slash\""),
            ("\\\"", "\"\\\\\\\"\""),
            ("b\u{1B}", "\"b\\u{001B}\""),
            ("\u{202E}x", "\"\\u{202E}x\""),
            ("caf\u{E9}", "\"caf\u{E9}\""),
            ("index:i\u{1B}x", "\"index:i\\u{001B}x\""),
        ]
        for (input, expected) in vectors {
            let actual = Migrator.quotedForDisplay(input)
            #expect(
                actual == expected,
                "input \(String(reflecting: input)): expected \(String(reflecting: expected)), got \(String(reflecting: actual))")
            #expect(
                Array(actual.utf8) == Array(expected.utf8),
                "bytes of input \(String(reflecting: input)): expected \(String(reflecting: expected)), got \(String(reflecting: actual))")
        }
    }
}
