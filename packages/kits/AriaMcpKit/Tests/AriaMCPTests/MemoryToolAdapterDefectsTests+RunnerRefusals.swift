// MemoryToolAdapterDefectsTests+RunnerRefusals.swift
//
// Every runner refusal is an isError true text result with its text unchanged.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension MemoryToolAdapterDefectsTests {

    // MARK: - Every runner refusal is an isError true text result

    /// File `body` at `path` the way the adapter's create does, but without the
    /// adapter's size cap. Content above the cap cannot be written through
    /// the adapter, yet a populated estate may already hold it.
    private func fileDirectly(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, path: String, body: String
    ) async throws {
        let frame = CaptureFrame(
            content: body,
            channel: .actuator,
            room: String(path.dropFirst("/memories/".count)),
            latticeAnchor: .udc("000"),
            addedBy: "memory-tool-defects-tests",
            embeddingModelID: "default",
            sensitivity: .normal,
            provenanceChannel: .mcpAgent,
            sourceType: .imported,
            wing: "memories"
        )
        _ = try await kit.capture(handle, frame, mode: .regular, now: Self.fixtureCaptureInstant)
    }

    @Test("refusal: missing command is an isError text result")
    func refusalMissingCommand() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        let reply = try await memory(dispatcher, ["path": .string("/memories/x.txt")])
        expectRefusal(reply, "Error: missing or invalid 'command' parameter")
    }

    @Test("refusal: unknown command is an isError text result")
    func refusalUnknownCommand() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        let reply = try await memory(dispatcher, ["command": .string("frobnicate")])
        expectRefusal(reply, "Error: unknown command frobnicate")
    }

    @Test("refusal: view of a path that does not exist is an isError text result")
    func refusalViewPathMissing() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        let reply = try await view(dispatcher, path: "/memories/nope.txt")
        expectRefusal(reply, "The path /memories/nope.txt does not exist. Please provide a valid path.")
    }

    @Test("refusal: a file over 999,999 lines is an isError text result")
    func refusalViewOverLineLimit() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        // 1,000,000 newlines make 1,000,001 lines. The adapter's own writes cannot
        // reach this (the size cap admits at most 102,401 lines), so the file is
        // filed directly.
        try await fileDirectly(kit, handle, path: "/memories/big.txt",
                               body: String(repeating: "\n", count: 1_000_000))
        let reply = try await view(dispatcher, path: "/memories/big.txt")
        expectRefusal(reply, "File /memories/big.txt exceeds maximum line limit of 999,999 lines.")
    }

    @Test("refusal: create without file_text is an isError text result")
    func refusalCreateMissingFileText() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        let reply = try await memory(dispatcher, [
            "command": .string("create"),
            "path": .string("/memories/x.txt"),
        ])
        expectRefusal(reply, "Error: missing 'file_text' parameter")
    }

    @Test("refusal: create over 102400 bytes is an isError text result and files nothing")
    func refusalCreateOverCap() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        let reply = try await memory(dispatcher, [
            "command": .string("create"),
            "path": .string("/memories/big.txt"),
            "file_text": .string(String(repeating: "b", count: Self.overCap)),
        ])
        expectRefusal(reply, Self.capRefusal)
        let shown = text(of: try await view(dispatcher, path: "/memories/big.txt"))
        #expect(shown == "The path /memories/big.txt does not exist. Please provide a valid path.",
                "a refused create must file nothing; got: \(shown)")
    }

    @Test("refusal: create of a path that already exists is an isError text result")
    func refusalCreateAlreadyExists() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/t.txt", body: "a")
        let reply = try await memory(dispatcher, [
            "command": .string("create"),
            "path": .string("/memories/t.txt"),
            "file_text": .string("again"),
        ])
        expectRefusal(reply, "Error: File /memories/t.txt already exists")
    }

    @Test("refusal: str_replace without old_str is an isError text result")
    func refusalStrReplaceMissingOldStr() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/t.txt", body: "a\nb\nc")
        let reply = try await memory(dispatcher, [
            "command": .string("str_replace"),
            "path": .string("/memories/t.txt"),
            "new_str": .string("x"),
        ])
        expectRefusal(reply, "Error: missing 'old_str' parameter")
    }

    @Test("refusal: str_replace on a path that does not exist is an isError text result")
    func refusalStrReplacePathMissing() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        let reply = try await memory(dispatcher, [
            "command": .string("str_replace"),
            "path": .string("/memories/nope.txt"),
            "old_str": .string("a"),
            "new_str": .string("x"),
        ])
        expectRefusal(reply, "Error: The path /memories/nope.txt does not exist. Please provide a valid path.")
    }

    @Test("refusal: str_replace with no match is an isError text result")
    func refusalStrReplaceNoMatch() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/t.txt", body: "a\nb\nc")
        let reply = try await memory(dispatcher, [
            "command": .string("str_replace"),
            "path": .string("/memories/t.txt"),
            "old_str": .string("zzz"),
            "new_str": .string("x"),
        ])
        expectRefusal(reply,
                      "No replacement was performed, old_str `zzz` did not appear verbatim in /memories/t.txt.")
    }

    @Test("refusal: str_replace with several matches is an isError text result")
    func refusalStrReplaceMultipleMatches() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/t.txt", body: "a\na")
        let reply = try await replaceA(dispatcher, path: "/memories/t.txt", with: "x")
        expectRefusal(reply,
                      "No replacement was performed. Multiple occurrences of old_str `a` in lines: 1, 2. "
                      + "Please ensure it is unique")
    }

    @Test("refusal: insert without insert_line is an isError text result")
    func refusalInsertMissingInsertLine() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/t.txt", body: "a\nb\nc")
        let reply = try await memory(dispatcher, [
            "command": .string("insert"),
            "path": .string("/memories/t.txt"),
            "insert_text": .string("x"),
        ])
        expectRefusal(reply, "Error: missing 'insert_line' parameter")
    }

    @Test("refusal: insert without insert_text is an isError text result")
    func refusalInsertMissingInsertText() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/t.txt", body: "a\nb\nc")
        let reply = try await memory(dispatcher, [
            "command": .string("insert"),
            "path": .string("/memories/t.txt"),
            "insert_line": .integer(0),
        ])
        expectRefusal(reply, "Error: missing 'insert_text' parameter")
    }

    @Test("refusal: insert on a path that does not exist is an isError text result")
    func refusalInsertPathMissing() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        let reply = try await memory(dispatcher, [
            "command": .string("insert"),
            "path": .string("/memories/nope.txt"),
            "insert_line": .integer(0),
            "insert_text": .string("x"),
        ])
        expectRefusal(reply, "Error: The path /memories/nope.txt does not exist")
    }

    @Test("refusal: insert_line past the end of the file is an isError text result")
    func refusalInsertLineOutOfRange() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/t.txt", body: "a\nb\nc")
        let reply = try await memory(dispatcher, [
            "command": .string("insert"),
            "path": .string("/memories/t.txt"),
            "insert_line": .integer(9),
            "insert_text": .string("x"),
        ])
        expectRefusal(reply,
                      "Error: Invalid `insert_line` parameter: 9. "
                      + "It should be within the range of lines of the file: [0, 3]")
    }

    @Test("insert with a negative insert_line is an isError text result that names the signed value and files nothing (pin)")
    func insertNegativeLineIsRefusedWithSignedValue() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/neg.txt", body: "a\nb")
        let before = try await drawerIDs(kit, handle)
        let reply = try await memory(dispatcher, [
            "command": .string("insert"),
            "path": .string("/memories/neg.txt"),
            "insert_line": .integer(-1),
            "insert_text": .string("x"),
        ])
        expectRefusal(reply,
                      "Error: Invalid `insert_line` parameter: -1. "
                      + "It should be within the range of lines of the file: [0, 2]")
        let shown = text(of: try await view(dispatcher, path: "/memories/neg.txt"))
        #expect(shown == "Here's the content of /memories/neg.txt with line numbers:\n     1\ta\n     2\tb",
                "the refused insert must leave the file as it was; got: \(shown)")
        try await expectDrawerSetUnchanged(kit, handle, before: before)
    }

    @Test("refusal: delete of the memory root is an isError text result")
    func refusalDeleteRoot() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        let reply = try await memory(dispatcher, [
            "command": .string("delete"),
            "path": .string("/memories"),
        ])
        expectRefusal(reply, "Error: Cannot delete the memory root directory")
    }

    @Test("refusal: delete of a path that does not exist is an isError text result")
    func refusalDeletePathMissing() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        let reply = try await memory(dispatcher, [
            "command": .string("delete"),
            "path": .string("/memories/nope.txt"),
        ])
        expectRefusal(reply, "Error: The path /memories/nope.txt does not exist")
    }

    @Test("refusal: rename of the memory root is an isError text result")
    func refusalRenameRoot() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        let reply = try await memory(dispatcher, [
            "command": .string("rename"),
            "old_path": .string("/memories"),
            "new_path": .string("/memories/x.txt"),
        ])
        expectRefusal(reply, "Error: Cannot rename the memory root directory")
    }

    @Test("refusal: rename from a path that does not exist is an isError text result")
    func refusalRenameSourceMissing() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        let reply = try await memory(dispatcher, [
            "command": .string("rename"),
            "old_path": .string("/memories/nope.txt"),
            "new_path": .string("/memories/y.txt"),
        ])
        expectRefusal(reply, "Error: The path /memories/nope.txt does not exist")
    }

    @Test("refusal: rename onto an existing path is an isError text result")
    func refusalRenameDestinationExists() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/a.txt", body: "one")
        try await createFile(dispatcher, path: "/memories/b.txt", body: "two")
        let reply = try await memory(dispatcher, [
            "command": .string("rename"),
            "old_path": .string("/memories/a.txt"),
            "new_path": .string("/memories/b.txt"),
        ])
        expectRefusal(reply, "Error: The destination /memories/b.txt already exists")
    }

    @Test("disabled guard is an isError text result (pin)")
    func disabledGuardIsErrorText() async throws {
        let (_, _, dispatcher) = try await makeHarness(environment: [:])
        let reply = try await view(dispatcher, path: "/memories")
        expectRefusal(reply,
                      "memory tool is disabled; run `mootx01 enable memory-tool` to activate it")
    }
}
