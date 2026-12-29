// ConformanceRunner.swift
//
// Backend-agnostic conformance fixture runner.
// Every backend produces identical observable results for the
// same fixture sequence under a deterministic seed.

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Substrate primitives (SimHash, Hamming, HLC and the like) are published by
// SubstrateTypes / SubstrateKernel / SubstrateML; do not reimplement them here.
// ─────────────────────────────────────────────────────────────────

public struct ConformanceRunner {
    public let backendName: String
    public let factory: StorageFactory
    let migrate: @Sendable (any Storage, SchemaDeclaration) async throws -> Void
    let marker: (@Sendable (any Storage, TableChange) async -> Void)?
    /// Whether the backend can hold a table created outside the opened schema.
    /// SQLite and PostgreSQL can: a `.custom` migration runs its DDL. InMemory
    /// cannot: its custom operations are no-ops and it refuses writes to tables no
    /// open or migration created. The undeclared half of the no-key-column fixture
    /// is skipped where this is false.
    public let supportsUndeclaredTables: Bool

    public init(
        backendName: String,
        supportsUndeclaredTables: Bool = true,
        marker: (@Sendable (any Storage, TableChange) async -> Void)? = nil,
        migrate: @escaping @Sendable (any Storage, SchemaDeclaration) async throws -> Void = { try await $0.migrate(to: $1) },
        factory: @escaping StorageFactory
    ) {
        self.backendName = backendName
        self.supportsUndeclaredTables = supportsUndeclaredTables
        self.factory = factory
        self.marker = marker
        self.migrate = migrate
    }

    // MARK: - Schema

    static let testSchema = SchemaDeclaration(
        kitID: "ConformanceTestKit",
        version: 1,
        tables: [
            TableDeclaration(
                name: "items",
                columns: [
                    .uuid("id"),
                    .bitmap("flags"),
                    .text("name"),
                    .int("count"),
                    .timestamp("created"),
                    .bool("active", nullable: true),
                    .float("score", nullable: true)
                ],
                primaryKey: ["id"]
            )
        ]
    )

    /// Schema exercising generated columns: a bitmap source column
    /// plus three derived columns covering mask, shift-then-mask,
    /// and a boolean presence test.
    static let generatedSchema = SchemaDeclaration(
        kitID: "ConformanceGeneratedKit",
        version: 1,
        tables: [
            TableDeclaration(
                name: "gen_items",
                columns: [
                    .uuid("id"),
                    .bitmap("flags"),
                    .text("name")
                ],
                primaryKey: ["id"],
                generatedColumns: [
                    GeneratedColumn(
                        name: "low_nibble",
                        type: .int,
                        expression: .bitAnd(.column("flags"), .literal(0x0F))
                    ),
                    GeneratedColumn(
                        name: "high_nibble",
                        type: .int,
                        expression: .bitAnd(.shiftRight(.column("flags"), 4), .literal(0x0F))
                    ),
                    GeneratedColumn(
                        name: "has_bit7",
                        type: .bool,
                        expression: .notEqual(.bitAnd(.column("flags"), .literal(0x80)), .literal(0))
                    )
                ]
            )
        ],
        indices: [
            IndexDeclaration(name: "idx_gen_low", table: "gen_items", columns: ["low_nibble"])
        ]
    )

    /// Schema with an append-only table: INSERT allowed, UPDATE and
    /// DELETE rejected by every backend.
    static let appendOnlySchema = SchemaDeclaration(
        kitID: "ConformanceAppendOnlyKit",
        version: 1,
        tables: [
            TableDeclaration(
                name: "ledger",
                columns: [
                    .uuid("id"),
                    .text("entry"),
                    .int("amount")
                ],
                primaryKey: ["id"],
                appendOnly: true
            )
        ]
    )
}
