// MemoryToolAdapterDefectsTests+TextRules.swift
//
// The scalar text rules (CRLF and combining marks) and the insert rule.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension MemoryToolAdapterDefectsTests {

    // MARK: - Scalar text rules

    /// A CRLF file views as three lines, split on LF alone: "a\r", "b\r" and "".
    @Test("crlf: view keeps the carriage return on its line and shows three lines")
    func crlfViewKeepsCarriageReturnOnItsLine() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/crlf.txt", body: "a\r\nb\r\n")
        let shown = text(of: try await view(dispatcher, path: "/memories/crlf.txt"))
        let expected = "Here's the content of /memories/crlf.txt with line numbers:\n"
            + "     1\ta\r\n     2\tb\r\n     3\t"
        // Bytes, not ==: the lines split on LF alone, so each CR is a byte of its own line.
        #expect(sameBytes(shown, expected),
                "the lines must be \"a\\r\", \"b\\r\" and empty, split on LF only; got \(shown.debugDescription)")
    }

    @Test("crlf: insert splits on LF only, so each CR stays on the line it ends")
    func crlfInsertSplitsOnLineFeedOnly() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/crlf.txt", body: "a\r\nb\r\n")
        let reply = try await memory(dispatcher, [
            "command": .string("insert"),
            "path": .string("/memories/crlf.txt"),
            "insert_line": .integer(1),
            "insert_text": .string("X"),
        ])
        #expect(text(of: reply) == "The file /memories/crlf.txt has been edited.", "got: \(text(of: reply))")
        try await expectLiveContents(kit, handle, path: "/memories/crlf.txt", ["a\r\nX\nb\r\n"])
    }

    @Test("crlf: a multiple-match refusal names each line the old_str is on, and changes nothing")
    func crlfMultipleMatchLineListNamesEachLine() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/crlf.txt", body: "x\r\ny\r\nx\r\n")
        let reply = try await memory(dispatcher, [
            "command": .string("str_replace"),
            "path": .string("/memories/crlf.txt"),
            "old_str": .string("x\r"),
            "new_str": .string("z"),
        ])
        expectRefusal(reply,
                      "No replacement was performed. Multiple occurrences of old_str `x\r` in lines: 1, 3. "
                      + "Please ensure it is unique")
        try await expectLiveContents(kit, handle, path: "/memories/crlf.txt", ["x\r\ny\r\nx\r\n"])
    }

    @Test("combining mark: str_replace of the base letter e finds it inside e plus a combining acute")
    func combiningMarkStrReplaceFindsBaseLetter() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/cafe.txt", body: "cafe\u{301}")
        let reply = try await memory(dispatcher, [
            "command": .string("str_replace"),
            "path": .string("/memories/cafe.txt"),
            "old_str": .string("e"),
            "new_str": .string("E"),
        ])
        #expect(text(of: reply) == Self.editedReply, "got: \(text(of: reply))")
        try await expectLiveContents(kit, handle, path: "/memories/cafe.txt", ["cafE\u{301}"])
    }

    @Test("combining mark: a precomposed e-acute is not found in e plus a combining acute")
    func combiningMarkStrReplacePrecomposedIsNotFound() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/acute.txt", body: "e\u{301}")
        let reply = try await memory(dispatcher, [
            "command": .string("str_replace"),
            "path": .string("/memories/acute.txt"),
            "old_str": .string("\u{E9}"),
            "new_str": .string("x"),
        ])
        expectRefusal(reply,
                      "No replacement was performed, old_str `\u{E9}` did not appear verbatim in /memories/acute.txt.")
        try await expectLiveContents(kit, handle, path: "/memories/acute.txt", ["e\u{301}"])
    }

    // MARK: - Insert rule

    @Test("insert of text ending in a blank line keeps one empty line")
    func insertTextDoubleNewlineKeepsOneEmptyLine() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/t.txt", body: "L1\nL2")
        let reply = try await memory(dispatcher, [
            "command": .string("insert"),
            "path": .string("/memories/t.txt"),
            "insert_line": .integer(1),
            "insert_text": .string("a\n\n"),
        ])
        #expect(text(of: reply) == "The file /memories/t.txt has been edited.", "got: \(text(of: reply))")
        try await expectLiveContents(kit, handle, path: "/memories/t.txt", ["L1\na\n\nL2"])
    }

    /// The file is "\n" (two empty lines), so the rule's one stripped newline is the only
    /// difference from a literal split. The runner refuses an empty file, so a
    /// newline-only file is the shortest one this rule can be pinned on.
    @Test("insert at line 0 of a newline-only file strips one newline from the text")
    func insertAtLineZeroOfNewlineOnlyFileStripsOneNewline() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/nl.txt", body: "\n")
        let reply = try await memory(dispatcher, [
            "command": .string("insert"),
            "path": .string("/memories/nl.txt"),
            "insert_line": .integer(0),
            "insert_text": .string("text\n\n"),
        ])
        #expect(text(of: reply) == "The file /memories/nl.txt has been edited.", "got: \(text(of: reply))")
        try await expectLiveContents(kit, handle, path: "/memories/nl.txt", ["text\n\n\n"])
    }
}
