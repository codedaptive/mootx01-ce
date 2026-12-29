// ExtractSubjectTests.swift
//
// HarnessMemoryIngest.extractSubject: first content line, truncation, filename fallback.
//
// Part of the Harness Memory Mode tests; the family and its coverage are
// described in HarnessMemoryTestsSupport.swift.

import Testing
import Foundation
@testable import MootInstallerCore

// MARK: - extractSubject tests

@Suite("HarnessMemoryIngest.extractSubject")
struct ExtractSubjectTests {

    @Test("returns first non-blank non-heading line from multi-line markdown")
    func returnsFirstContentLine() {
        let content = """
        # Project Notes

        This is the first real line.
        And another line.
        """
        let result = HarnessMemoryIngest.extractSubject(from: content, fileName: "notes.md")
        #expect(result == "This is the first real line.")
    }

    @Test("truncates long first content line at 120 characters")
    func truncatesAt120Chars() {
        let longLine = String(repeating: "x", count: 200)
        let content = "# Heading\n\(longLine)"
        let result = HarnessMemoryIngest.extractSubject(from: content, fileName: "notes.md")
        #expect(result.count == 120)
        #expect(result == String(repeating: "x", count: 120))
    }

    @Test("truncates at 120 extended grapheme clusters")
    func truncatesAt120GraphemeClusters() {
        let content = "# Heading\n" + String(repeating: "🇯🇵", count: 130)
        let result = HarnessMemoryIngest.extractSubject(from: content, fileName: "notes.md")
        #expect(result == String(repeating: "🇯🇵", count: 120))
        #expect(result.count == 120)
        #expect(result.unicodeScalars.count == 240)
    }

    @Test("falls back to filename stem when content is all headings")
    func fallbackOnHeadingOnlyContent() {
        let content = """
        # Heading One
        ## Heading Two
        ### Heading Three
        """
        let result = HarnessMemoryIngest.extractSubject(from: content, fileName: "my-notes.md")
        #expect(result == "my-notes")
    }

    @Test("falls back to filename stem when content is all blank lines")
    func fallbackOnBlankContent() {
        let result = HarnessMemoryIngest.extractSubject(from: "\n\n\n", fileName: "ideas.md")
        #expect(result == "ideas")
    }

    @Test("falls back to filename stem for non-.md files")
    func fallbackForNonMdFile() {
        let result = HarnessMemoryIngest.extractSubject(from: "", fileName: "config.json")
        #expect(result == "config.json")
    }

    @Test("trims whitespace from content line")
    func trimsWhitespace() {
        let content = "   leading and trailing spaces   "
        let result = HarnessMemoryIngest.extractSubject(from: content, fileName: "notes.md")
        #expect(result == "leading and trailing spaces")
    }
}
