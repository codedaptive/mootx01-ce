// KitIDValidationExpectationFixtures.swift
//
// The refusal, sentinel and probe expectations of PostgreSQLKitIDValidationTests
// (KitIDValidationTests.swift).

import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

extension PostgreSQLKitIDValidationTests {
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

    /// Each `(from, to)` rename must be refused with constraintViolation, and the snapshot must not change.
    func expectRenamesRefused(
        _ storage: any Storage, _ read: (String) async throws -> [String], pairs: [(String, String)]
    ) async {
        for (from, to) in pairs {
            let label = "rename \(from.debugDescription) to \(to.debugDescription)"
            let before = await snapshot(storage, read, kits: Self.renameKits, tables: ["drawers"])
            await Self.expectConstraintViolation(label) {
                _ = try await storage.renameSchemaKit(from: from, to: to)
            }
            let after = await snapshot(storage, read, kits: Self.renameKits, tables: ["drawers"])
            let diff = Self.changes(before, after)
            #expect(diff.isEmpty, "\(label) changed state: \(diff)")
        }
    }

    /// Inserts a sentinel into `table`, then requires it to be the stream's first change.
    /// Registration defaults to an id-only probe, which fails if a wider layout remains;
    /// rename uses drawers with its required name.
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

    /// Closes a registration case. The narrow probe migrate and its sentinel run here; a failure of either is
    /// recorded as an assertion issue and does not throw, so the case still reaches its cleanup.
    func expectProbeAccepted(_ storage: any Storage, _ stream: AsyncStream<TableChange>) async {
        do {
            try await storage.migrate(to: Self.probeLayout())
            try await expectSentinelFirst(storage, stream)
        } catch {
            Issue.record("the declaration probe or its sentinel failed: \(error)")
        }
    }
}
