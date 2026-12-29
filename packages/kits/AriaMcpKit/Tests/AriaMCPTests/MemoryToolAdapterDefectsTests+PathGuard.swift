// MemoryToolAdapterDefectsTests+PathGuard.swift
//
// The path guard: segment-aware, refuses hidden components, and refuses each check with
// the shared -32602 object.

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

    // MARK: - Path guard

    /// One path vector. A refused vector expects a JSONRPCError with invalidParams
    /// and `expected` as its exact message. An accepted vector expects a reply whose
    /// text starts with `expected`.
    struct PathCase: Sendable, CustomTestStringConvertible {
        let path: String
        let refused: Bool
        let expected: String
        var testDescription: String { path }
    }

    static let pathCases: [PathCase] = [
        // Accepted: the root and its trailing-slash form, then names with dots that do not lead a segment.
        PathCase(path: "/memories", refused: false,
                 expected: "Here're the files and directories up to 2 levels deep in /memories, excluding"),
        PathCase(path: "/memories/", refused: false,
                 expected: "Here're the files and directories up to 2 levels deep in /memories/, excluding"),
        PathCase(path: "/memories/a.txt", refused: false,
                 expected: "The path /memories/a.txt does not exist."),
        PathCase(path: "/memories/sub/a.txt", refused: false,
                 expected: "The path /memories/sub/a.txt does not exist."),
        PathCase(path: "/memories/a.b/c", refused: false,
                 expected: "The path /memories/a.b/c does not exist."),
        // Refused by the segment boundary: the prefix is a path segment, not a string prefix.
        PathCase(path: "/memories2/x", refused: true,
                 expected: "Path must start with /memories: /memories2/x"),
        PathCase(path: "/memoriesx", refused: true,
                 expected: "Path must start with /memories: /memoriesx"),
        // Refused as hidden: any non-empty segment that begins with ".".
        PathCase(path: "/memories/.hidden", refused: true,
                 expected: "Hidden path components not allowed: /memories/.hidden"),
        PathCase(path: "/memories/sub/.git/x", refused: true,
                 expected: "Hidden path components not allowed: /memories/sub/.git/x"),
        PathCase(path: "/memories/./x", refused: true,
                 expected: "Hidden path components not allowed: /memories/./x"),
    ]

    @Test("view path guard refuses or admits each path vector", arguments: MemoryToolAdapterDefectsTests.pathCases)
    func viewPathGuard(_ c: PathCase) async throws {
        let (_, _, dispatcher) = try await makeHarness()
        let arguments: JSONValue = .object([
            "command": .string("view"),
            "path": .string(c.path),
        ])
        if c.refused {
            do {
                let reply = try await dispatcher.dispatch(name: "memory", arguments: arguments)
                Issue.record("\(c.path) must be refused with a JSON-RPC error; got reply: \(text(of: reply))")
            } catch let error as JSONRPCError {
                #expect(error.code == JSONRPCErrorCode.invalidParams, "\(c.path): got code \(error.code)")
                #expect(error.message == c.expected, "\(c.path): got message: \(error.message)")
            }
        } else {
            let reply = text(of: try await dispatcher.dispatch(name: "memory", arguments: arguments))
            #expect(reply.hasPrefix(c.expected), "\(c.path) must be admitted; got: \(reply)")
        }
    }

    /// rename validates new_path with the same guard. A hidden destination is
    /// refused, and the source file stays where it was.
    @Test("rename into a hidden path component is refused and the source stays")
    func renameIntoHiddenComponentIsRefused() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/src.txt", body: "rename body")
        do {
            let reply = try await memory(dispatcher, [
                "command": .string("rename"),
                "old_path": .string("/memories/src.txt"),
                "new_path": .string("/memories/.x"),
            ])
            Issue.record("a hidden rename destination must be refused; got reply: \(text(of: reply))")
        } catch let error as JSONRPCError {
            #expect(error.code == JSONRPCErrorCode.invalidParams, "got code \(error.code)")
            #expect(error.message == "Hidden path components not allowed: /memories/.x",
                    "got message: \(error.message)")
        }
        let source = text(of: try await view(dispatcher, path: "/memories/src.txt"))
        #expect(source == "Here's the content of /memories/src.txt with line numbers:\n     1\trename body",
                "the refused rename must leave the source in place; got: \(source)")
    }

    /// old_path is checked by the same guard: a hidden source is refused before
    /// anything is read or moved.
    @Test("rename from a hidden path component is refused with the same guard")
    func renameFromHiddenComponentIsRefused() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        do {
            let reply = try await memory(dispatcher, [
                "command": .string("rename"),
                "old_path": .string("/memories/.x"),
                "new_path": .string("/memories/y.txt"),
            ])
            Issue.record("a hidden rename source must be refused; got reply: \(text(of: reply))")
        } catch let error as JSONRPCError {
            #expect(error.code == JSONRPCErrorCode.invalidParams, "got code \(error.code)")
            #expect(error.message == "Hidden path components not allowed: /memories/.x",
                    "got message: \(error.message)")
        }
    }

    // MARK: - Path guard shape

    @Test("path guard check 1: an absent path is the missing-argument object")
    func pathGuardCheck1AbsentPath() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        let outcome = try await callOutcome(dispatcher, ["command": .string("view")])
        expectJSONRPCError(outcome, Self.invalidArgument(
            "Missing required argument 'path'.", key: "path",
            correction: "Provide a non-null value for path."))
    }

    @Test("path guard check 1: a null path is the must-be-a-string object")
    func pathGuardCheck1NullPath() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        let outcome = try await callOutcome(dispatcher, [
            "command": .string("view"),
            "path": .null,
        ])
        expectJSONRPCError(outcome, Self.invalidArgument(
            "Argument 'path' must be a string.", key: "path",
            correction: "Provide path as a string."))
    }

    @Test("path guard check 1: a non-string path is the must-be-a-string object")
    func pathGuardCheck1NonStringPath() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        let outcome = try await callOutcome(dispatcher, [
            "command": .string("view"),
            "path": .integer(3),
        ])
        expectJSONRPCError(outcome, Self.invalidArgument(
            "Argument 'path' must be a string.", key: "path",
            correction: "Provide path as a string."))
    }

    @Test("path guard check 2: a URL-encoded traversal is refused with no correction")
    func pathGuardCheck2UrlEncoded() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        let outcome = try await callOutcome(dispatcher, [
            "command": .string("view"),
            "path": .string("/memories/%2e%2e/x"),
        ])
        expectJSONRPCError(outcome, Self.invalidArgument(
            "URL-encoded traversal in path: /memories/%2e%2e/x", key: "path"))
    }

    @Test("path guard check 3: a dot-dot traversal is refused with no correction")
    func pathGuardCheck3Traversal() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        let outcome = try await callOutcome(dispatcher, [
            "command": .string("view"),
            "path": .string("/memories/../x"),
        ])
        expectJSONRPCError(outcome, Self.invalidArgument(
            "Path traversal detected: /memories/../x", key: "path"))
    }

    @Test("path guard check 4: a path outside /memories is refused with no correction")
    func pathGuardCheck4OutsideRoot() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        let outcome = try await callOutcome(dispatcher, [
            "command": .string("view"),
            "path": .string("/etc/passwd"),
        ])
        expectJSONRPCError(outcome, Self.invalidArgument(
            "Path must start with /memories: /etc/passwd", key: "path"))
    }

    @Test("path guard check 5: a hidden path component is refused with no correction")
    func pathGuardCheck5Hidden() async throws {
        let (_, _, dispatcher) = try await makeHarness()
        let outcome = try await callOutcome(dispatcher, [
            "command": .string("view"),
            "path": .string("/memories/.secret"),
        ])
        expectJSONRPCError(outcome, Self.invalidArgument(
            "Hidden path components not allowed: /memories/.secret", key: "path"))
    }
}
