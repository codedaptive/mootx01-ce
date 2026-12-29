// SQLQuotingTests.swift
//
// The public `SQLQuoting` doubles every quote scalar. Outputs are compared as
// UTF-8 bytes so a quoter that normalises the text cannot pass. The vectors are
// the SPEC I-21a shared set. The vectors with a combining mark after the quote
// are the ones a `Character`-based quoter gets wrong. The vectors with an astral scalar beside the quote check that the
// scalar passes through unchanged and the quote is still doubled. The rest are
// regression vectors for the plain cases.

import Testing
import PersistenceKit

@Suite("SQLQuoting")
struct SQLQuotingTests {

    @Test("a string literal doubles every single quote by scalar")
    func quoteStringLiteralDoublesEverySingleQuote() {
        let cases: [(String, String)] = [
            ("", "''"),
            ("plain", "'plain'"),
            ("it's", "'it''s'"),
            ("end'", "'end'''"),
            ("a''b", "'a''''b'"),
            ("it'\u{301}s", "'it''\u{301}s'"),
            ("'\u{301}\u{302}x", "'''\u{301}\u{302}x'"),
            ("x'\u{301}", "'x''\u{301}'"),
            // A double quote is not special inside a string literal.
            ("a\"\u{301}b", "'a\"\u{301}b'"),
            // A quote beside an astral scalar (four UTF-8 bytes, two UTF-16 units).
            ("'\u{1F600}", "'''\u{1F600}'"),
            ("\u{1F600}'", "'\u{1F600}'''"),
        ]
        for (input, expected) in cases {
            #expect(Array(SQLQuoting.stringLiteral(input).utf8) == Array(expected.utf8),
                    "input \(Array(input.unicodeScalars))")
        }
    }

    @Test("an identifier doubles every double quote by scalar")
    func quoteIdentifierDoublesEveryDoubleQuote() {
        let cases: [(String, String)] = [
            ("t", "\"t\""),
            ("a\"b", "\"a\"\"b\""),
            ("end\"", "\"end\"\"\""),
            ("a\"\"b", "\"a\"\"\"\"b\""),
            ("q\"\u{301}t", "\"q\"\"\u{301}t\""),
            ("x\"\u{301}", "\"x\"\"\u{301}\""),
            // A single quote is not special inside an identifier.
            ("it'\u{301}s", "\"it'\u{301}s\""),
            // An empty identifier is two wrapping quotes.
            ("", "\"\""),
            // A double quote beside an astral scalar.
            ("\"\u{1F600}", "\"\"\"\u{1F600}\""),
            ("\u{1F600}\"", "\"\u{1F600}\"\"\""),
        ]
        for (input, expected) in cases {
            #expect(Array(SQLQuoting.identifier(input).utf8) == Array(expected.utf8),
                    "input \(Array(input.unicodeScalars))")
        }
    }
}
