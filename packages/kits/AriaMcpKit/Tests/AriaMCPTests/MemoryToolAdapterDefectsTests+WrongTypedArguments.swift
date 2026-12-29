// MemoryToolAdapterDefectsTests+WrongTypedArguments.swift
//
// A wrong-typed argument is refused with the shared -32602 object and writes nothing.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension MemoryToolAdapterDefectsTests {

    // MARK: - Wrong-typed arguments are the shared -32602 object

    @Test("insert_line as a string is refused with the shared -32602 object; nothing is written")
    func wrongTypedInsertLineIsInvalidArgument() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/t.txt", body: "a\nb\nc")
        let before = try await drawerIDs(kit, handle)
        let outcome = try await callOutcome(dispatcher, [
            "command": .string("insert"),
            "path": .string("/memories/t.txt"),
            "insert_line": .string("1"),
            "insert_text": .string("x"),
        ])
        expectJSONRPCError(outcome, Self.invalidArgument(
            "Argument 'insert_line' must be an integer.", key: "insert_line",
            correction: "Provide insert_line as an integer."))
        try await expectDrawerSetUnchanged(kit, handle, before: before)
        try await expectLiveContents(kit, handle, path: "/memories/t.txt", ["a\nb\nc"])
    }

    @Test("insert_line as a non-integer number is refused with the shared -32602 object; nothing is written")
    func nonIntegerInsertLineIsInvalidArgument() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/t.txt", body: "a\nb\nc")
        let before = try await drawerIDs(kit, handle)
        let outcome = try await callOutcome(dispatcher, [
            "command": .string("insert"),
            "path": .string("/memories/t.txt"),
            "insert_line": .double(1.5),
            "insert_text": .string("x"),
        ])
        expectJSONRPCError(outcome, Self.invalidArgument(
            "Argument 'insert_line' must be an integer.", key: "insert_line",
            correction: "Provide insert_line as an integer."))
        try await expectDrawerSetUnchanged(kit, handle, before: before)
        try await expectLiveContents(kit, handle, path: "/memories/t.txt", ["a\nb\nc"])
    }

    @Test("insert_line as an integer-valued JSON double is accepted and the text lands at that line")
    func integerValuedDoubleInsertLineIsAccepted() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/d.txt", body: "L1\nL2")
        let outcome = try await callOutcome(dispatcher, [
            "command": .string("insert"),
            "path": .string("/memories/d.txt"),
            "insert_line": .double(1.0),
            "insert_text": .string("X"),
        ])
        switch outcome {
        case .reply(let reply):
            #expect(reply.objectValue?["isError"] == .bool(false),
                    "1.0 is a whole number, so the insert must succeed; got: \(text(of: reply))")
            #expect(text(of: reply) == "The file /memories/d.txt has been edited.", "got: \(text(of: reply))")
        case .refused(let error):
            Issue.record("insert_line 1.0 is a whole number and must be accepted; the call was refused with \(error)")
        }
        try await expectLiveContents(kit, handle, path: "/memories/d.txt", ["L1\nX\nL2"])
    }

    @Test("new_str as a number is refused with the shared -32602 object; the content is unchanged")
    func wrongTypedNewStrIsInvalidArgument() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/t.txt", body: "a\nb\nc")
        let before = try await drawerIDs(kit, handle)
        let outcome = try await callOutcome(dispatcher, [
            "command": .string("str_replace"),
            "path": .string("/memories/t.txt"),
            "old_str": .string("a"),
            "new_str": .integer(5),
        ])
        expectJSONRPCError(outcome, Self.invalidArgument(
            "Argument 'new_str' must be a string.", key: "new_str",
            correction: "Provide new_str as a string."))
        try await expectDrawerSetUnchanged(kit, handle, before: before)
        try await expectLiveContents(kit, handle, path: "/memories/t.txt", ["a\nb\nc"])
    }

    @Test("file_text null is refused with the shared -32602 object; no drawer is filed at the path")
    func nullFileTextIsInvalidArgument() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        let outcome = try await callOutcome(dispatcher, [
            "command": .string("create"),
            "path": .string("/memories/n.txt"),
            "file_text": .null,
        ])
        expectJSONRPCError(outcome, Self.invalidArgument(
            "Argument 'file_text' must be a string.", key: "file_text",
            correction: "Provide file_text as a string."))
        try await expectLiveContents(kit, handle, path: "/memories/n.txt", [])
    }

    @Test("old_str null is refused with the shared -32602 object; the content is unchanged")
    func nullOldStrIsInvalidArgument() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/t.txt", body: "a\nb\nc")
        let before = try await drawerIDs(kit, handle)
        let outcome = try await callOutcome(dispatcher, [
            "command": .string("str_replace"),
            "path": .string("/memories/t.txt"),
            "old_str": .null,
            "new_str": .string("x"),
        ])
        expectJSONRPCError(outcome, Self.invalidArgument(
            "Argument 'old_str' must be a string.", key: "old_str",
            correction: "Provide old_str as a string."))
        try await expectDrawerSetUnchanged(kit, handle, before: before)
        try await expectLiveContents(kit, handle, path: "/memories/t.txt", ["a\nb\nc"])
    }
}
