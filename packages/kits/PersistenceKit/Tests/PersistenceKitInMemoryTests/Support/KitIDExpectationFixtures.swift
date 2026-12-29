// KitIDExpectationFixtures.swift
//
// The outcome checks of InMemoryKitIDValidationTests: the error a call must throw,
// refused renames, and the sentinel that proves a feed is live. The suite is
// in KitIDValidationTests.swift.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing

extension InMemoryKitIDValidationTests {

    /// Requires `body` to throw constraintViolation. Any other outcome is an issue.
    static func expectConstraintViolation(
        _ label: String, sourceLocation: SourceLocation = #_sourceLocation, _ body: () async throws -> Void
    ) async {
        do {
            try await body()
            Issue.record("\(label): the call accepted an invalid kit ID", sourceLocation: sourceLocation)
        } catch StorageError.constraintViolation(detail: _) {
        } catch {
            Issue.record("\(label): expected constraintViolation, got \(error)", sourceLocation: sourceLocation)
        }
    }

    /// Requires `body` to throw invalidIdentifier naming `expected`, compared as UTF-8 bytes.
    static func expectInvalidIdentifier(
        _ label: String, named expected: String, sourceLocation: SourceLocation = #_sourceLocation,
        _ body: () async throws -> Void
    ) async {
        do {
            try await body()
            Issue.record("\(label): the call accepted an invalid identifier", sourceLocation: sourceLocation)
        } catch StorageError.invalidIdentifier(let name) {
            #expect(Array(name.utf8) == Array(expected.utf8),
                    "\(label): reported \(Array(name.utf8)), expected \(Array(expected.utf8))",
                    sourceLocation: sourceLocation)
        } catch {
            Issue.record("\(label): expected invalidIdentifier(name: \(expected)), got \(error)",
                         sourceLocation: sourceLocation)
        }
    }

    /// Each `(from, to)` rename must be refused with constraintViolation, and the facts of the
    /// kits and of `drawers` must not change.
    func expectRenamesRefused(_ storage: any Storage, pairs: [(String, String)]) async {
        let kits = Set(Self.renameKits + pairs.flatMap { [$0.0, $0.1] }).sorted()
        var before = await snapshot(storage, kits: kits, tables: ["drawers"])
        for (from, to) in pairs {
            let label = "rename \(from.debugDescription) to \(to.debugDescription)"
            await Self.expectConstraintViolation(label) {
                _ = try await storage.renameSchemaKit(from: from, to: to)
            }
            let after = await snapshot(storage, kits: kits, tables: ["drawers"])
            let diff = Self.changes(before, after)
            #expect(diff.isEmpty, "\(label) changed state: \(diff)")
            before = after
        }
    }

    /// Inserts a sentinel into `table`, then requires it to be the stream's first change.
    /// Registration uses the narrow probe by default; rename uses drawers with its required name.
    func expectSentinelFirst(
        _ storage: any Storage, _ stream: AsyncStream<TableChange>,
        table: String = "kit_id_refused_probe", extraValues: [String: TypedValue] = [:]
    ) async throws {
        let sentinel = UUID()
        var values = extraValues
        values["id"] = .uuid(sentinel)
        _ = try await storage.rowStore.insert(table: table, values: values)
        var iterator = stream.makeAsyncIterator()
        let delivered = await iterator.next()
        #expect(delivered?.rowKey == sentinel,
                "the first change after the refusals must be the sentinel, got \(String(describing: delivered))")
    }
}
