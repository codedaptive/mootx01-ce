// InMemoryNullSemanticsTests+IndexAgreement.swift
//
// InMemoryNullSemanticsTests: index and scan agree (gate 5). The checks are in
// Support/NullIndexAgreementFixtures.swift; the suite and its fixtures are in
// InMemoryNullSemanticsTests.swift.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitInMemory

extension InMemoryNullSemanticsTests {

    // MARK: - Gate 5: index and scan agree

    /// On a declared index over `s`, `eq(s, NULL)` returns the rows an unindexed
    /// store and the `.or` scan return: none, since a NULL operand has no index key.
    @Test func declaredIndexEqNullMatchesScan() async throws {
        try await expectDeclaredIndexMatchesScan(.eq(nullsCol("s"), .null), expected: [])
    }

    /// On a declared index over `s`, `in(s, [NULL, "abc"])` returns the rows an
    /// unindexed store and the `.or` scan return: the row `"abc"` matches, and
    /// the NULL member adds none.
    @Test func declaredIndexInWithNullMatchesScan() async throws {
        try await expectDeclaredIndexMatchesScan(.in(nullsCol("s"), [.null, .text("abc")]), expected: ["n1"])
    }

    /// On a nullable TEXT primary key, `eq(id, NULL)` returns the rows the `.or`
    /// scan returns: none. The NULL-keyed row is UNKNOWN.
    @Test func keyIndexEqNullMatchesScan() async throws {
        try await expectKeyIndexMatchesScan(.eq(Column(table: "kv", name: "id"), .null), expected: [])
    }

    /// On a nullable TEXT primary key, `in(id, [NULL, k1])` returns the row
    /// `k1` and agrees with the `.or` scan; the NULL member adds none.
    @Test func keyIndexInWithNullMatchesScan() async throws {
        try await expectKeyIndexMatchesScan(.in(Column(table: "kv", name: "id"), [.null, .text("k1")]), expected: [1])
    }
}
