// MemoryToolAdapterDefectsTests+WriteLimits.swift
//
// Writes the runner refuses for their content or their storage: the 102400-byte cap on
// create, str_replace and insert, a storage failure, and a write that would leave a file empty.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension MemoryToolAdapterDefectsTests {

    // MARK: - Size cap on str_replace and insert

    /// str_replace whose resulting content is 102401 bytes is refused with the cap
    /// text, and the file and the estate's drawers are unchanged.
    @Test("str_replace past 102400 bytes is an isError refusal; the file and drawers are unchanged")
    func strReplaceOverCapIsRefused() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/cap.txt", body: "a")
        let before = try await drawerIDs(kit, handle)

        let reply = try await replaceA(dispatcher, path: "/memories/cap.txt",
                                       with: String(repeating: "b", count: Self.overCap))
        expectRefusal(reply, Self.capRefusal)

        let after = try await drawerIDs(kit, handle)
        #expect(after == before, "a refused edit must not file a drawer")
        let shown = text(of: try await view(dispatcher, path: "/memories/cap.txt"))
        #expect(shown == "Here's the content of /memories/cap.txt with line numbers:\n     1\ta",
                "the refused edit must leave the file as it was; got: \(shown)")
    }

    /// str_replace whose resulting content is exactly 102400 bytes is accepted and
    /// stored whole (pin: the boundary on the accepting side).
    @Test("str_replace producing exactly 102400 bytes is accepted (pin)")
    func strReplaceAtCapIsAccepted() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/cap.txt", body: "a")
        let body = String(repeating: "b", count: Self.cap)

        let reply = try await replaceA(dispatcher, path: "/memories/cap.txt", with: body)
        #expect(text(of: reply) == Self.editedReply, "got: \(text(of: reply))")

        let shown = text(of: try await view(dispatcher, path: "/memories/cap.txt"))
        let expected = "Here's the content of /memories/cap.txt with line numbers:\n     1\t" + body
        // Compare through a Bool: a failing #expect on two 100 KB strings would print both.
        let matches = shown == expected
        #expect(matches, "the 102400-byte body must be stored and shown whole; shown \(shown.utf8.count) bytes")
    }

    /// insert whose resulting content is 102402 bytes ("a", a newline, then 102400
    /// bytes is over the cap by one) is refused, and the file and drawers are unchanged.
    @Test("insert past 102400 bytes is an isError refusal; the file and drawers are unchanged")
    func insertOverCapIsRefused() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/cap.txt", body: "a")
        let before = try await drawerIDs(kit, handle)

        // Resulting content: "a", a newline, then cap - 1 bytes, which is cap + 1 bytes.
        let reply = try await memory(dispatcher, [
            "command": .string("insert"),
            "path": .string("/memories/cap.txt"),
            "insert_line": .integer(1),
            "insert_text": .string(String(repeating: "b", count: Self.cap - 1)),
        ])
        expectRefusal(reply, Self.capRefusal)

        let after = try await drawerIDs(kit, handle)
        #expect(after == before, "a refused insert must not file a drawer")
        let shown = text(of: try await view(dispatcher, path: "/memories/cap.txt"))
        #expect(shown == "Here's the content of /memories/cap.txt with line numbers:\n     1\ta",
                "the refused insert must leave the file as it was; got: \(shown)")
    }

    /// insert whose resulting content is exactly 102400 bytes is accepted and stored
    /// whole (pin: the boundary on the accepting side).
    @Test("insert producing exactly 102400 bytes is accepted (pin)")
    func insertAtCapIsAccepted() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/cap.txt", body: "a")
        // "a", a newline, then cap - 2 bytes: exactly cap bytes.
        let body = String(repeating: "b", count: Self.cap - 2)

        let reply = try await memory(dispatcher, [
            "command": .string("insert"),
            "path": .string("/memories/cap.txt"),
            "insert_line": .integer(1),
            "insert_text": .string(body),
        ])
        #expect(text(of: reply) == "The file /memories/cap.txt has been edited.", "got: \(text(of: reply))")

        let shown = text(of: try await view(dispatcher, path: "/memories/cap.txt"))
        let expected = "Here's the content of /memories/cap.txt with line numbers:\n     1\ta\n     2\t" + body
        let matches = shown == expected
        #expect(matches, "the 102400-byte content must be stored and shown whole; shown \(shown.utf8.count) bytes")
    }

    /// create of exactly 102400 bytes is accepted and stored whole (pin).
    @Test("create of exactly 102400 bytes is accepted (pin)")
    func createAtCapIsAccepted() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        let body = String(repeating: "b", count: Self.cap)
        try await createFile(dispatcher, path: "/memories/cap.txt", body: body)

        let shown = text(of: try await view(dispatcher, path: "/memories/cap.txt"))
        let expected = "Here's the content of /memories/cap.txt with line numbers:\n     1\t" + body
        let matches = shown == expected
        #expect(matches, "the 102400-byte body must be stored and shown whole; shown \(shown.utf8.count) bytes")
    }

    // MARK: - Storage failures are isError text results

    /// Assert that one `memory` command on a failing estate answers an isError text result whose
    /// text is `expected`. A thrown error is the wrong answer, and is reported with the error named.
    private func expectStorageFailureReply(
        _ dispatcher: ToolDispatcher, _ arguments: [String: JSONValue], text expected: String,
        sourceLocation: SourceLocation = #_sourceLocation
    ) async {
        do {
            let reply = try await memory(dispatcher, arguments)
            expectRefusal(reply, expected, sourceLocation: sourceLocation)
        } catch {
            Issue.record("a storage failure must answer an isError text result \"\(expected)\"; the call threw \(error)",
                         sourceLocation: sourceLocation)
        }
    }

    @Test("a storage failure reading the memories wing is an isError text result")
    func storageFailureWhileReadingWingIsErrorResult() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        try await kit.close(handle)
        await expectStorageFailureReply(dispatcher, [
            "command": .string("view"),
            "path": .string("/memories"),
        ], text: "Error: storage failure while reading the memories wing")
    }

    @Test("a storage failure filing a create is an isError text result, and no file is filed")
    func storageFailureWhileFilingIsErrorResult() async throws {
        let (kit, handle, dispatcher, failure) = try await makeWriteFailureHarness()
        await failure.armStorageFailure()
        await expectStorageFailureReply(dispatcher, [
            "command": .string("create"),
            "path": .string("/memories/s.txt"),
            "file_text": .string("s body"),
        ], text: "Error: storage failure while filing /memories/s.txt")
        #expect(await failure.serializableThrowCount == 1)
        try await expectLiveContents(kit, handle, path: "/memories/s.txt", [])
    }

    @Test("a storage failure withdrawing a drawer is an isError text result, and the drawer stays live")
    func storageFailureWhileWithdrawingIsErrorResult() async throws {
        let (kit, handle, dispatcher, failure) = try await makeWriteFailureHarness()
        try await createFile(dispatcher, path: "/memories/d.txt", body: "d body")
        let shown = text(of: try await view(dispatcher, path: "/memories/d.txt"))
        #expect(shown == "Here's the content of /memories/d.txt with line numbers:\n     1\td body",
                "the read must succeed before the write fault is armed; got: \(shown)")
        await failure.armStorageFailure()
        await expectStorageFailureReply(dispatcher, [
            "command": .string("delete"),
            "path": .string("/memories/d.txt"),
        ], text: "Error: storage failure while withdrawing /memories/d.txt")
        #expect(await failure.serializableThrowCount == 1)
        try await expectLiveContents(kit, handle, path: "/memories/d.txt", ["d body"])
    }

    // MARK: - A memory file is never empty

    @Test("create with empty file_text is an isError text result and files nothing")
    func createWithEmptyFileTextIsRefused() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        let before = try await drawerIDs(kit, handle)
        let reply = try await memory(dispatcher, [
            "command": .string("create"),
            "path": .string("/memories/e.txt"),
            "file_text": .string(""),
        ])
        expectRefusal(reply, "Error: File content cannot be empty")
        try await expectDrawerSetUnchanged(kit, handle, before: before)
        let shown = text(of: try await view(dispatcher, path: "/memories/e.txt"))
        #expect(shown == "The path /memories/e.txt does not exist. Please provide a valid path.",
                "a refused create must file nothing; got: \(shown)")
    }

    @Test("str_replace that would empty a file is an isError text result; the file and drawers are unchanged")
    func strReplaceThatEmptiesFileIsRefused() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/s.txt", body: "abc")
        let before = try await drawerIDs(kit, handle)
        let reply = try await memory(dispatcher, [
            "command": .string("str_replace"),
            "path": .string("/memories/s.txt"),
            "old_str": .string("abc"),
            "new_str": .string(""),
        ])
        expectRefusal(reply, "Error: File content cannot be empty")
        try await expectLiveContents(kit, handle, path: "/memories/s.txt", ["abc"])
        try await expectDrawerSetUnchanged(kit, handle, before: before)
    }
}
