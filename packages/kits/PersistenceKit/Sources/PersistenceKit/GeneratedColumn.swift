// GeneratedColumn.swift
//
// First-class generated (computed) columns. The structured expression
// algebra that defines them is `GeneratedExpression`
// (GeneratedExpression.swift). They serve the
// GeniusLocus bitmap layout: LocusKit declares functional columns
// such as the state cluster `(adjective_bitmap & 0xF)` or a
// six-bit field extract `(adjective_bitmap >> 6) & 0x3F`, then
// indexes them with an ordinary IndexDeclaration. (Field semantics:
// LocusKit/Adjectives.swift is the source of truth for the adjective
// axes; PersistenceKit cannot import it — LocusKit depends on
// PersistenceKit — so this file sees only the raw bit algebra.)
//
// Why structured, not a SQL string. A SQL-text generated column
// would be the same anti-pattern as SchemaOperation.custom: it
// pushes backend-specific text into the declaration, and the
// InMemory backend cannot evaluate arbitrary SQL. A structured
// expression has exactly one meaning that every backend realizes
// faithfully: SQLite and PostgreSQL render it to identical
// bit-operator DDL inside GENERATED ALWAYS AS (...) STORED;
// InMemory evaluates it directly against the row at write time.
// One expression, three faithful realizations, no escape hatch.

import Foundation
import SubstrateTypes
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// CI catches drift four ways. See packages/libs/Substrate{Types,
// Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────

/// A column whose value is computed from an expression over other
/// columns in the same row. Always STORED: PostgreSQL has no
/// VIRTUAL generated columns, so STORED is the only representation
/// that both SQL backends honor identically. The InMemory backend
/// materializes the value on every row write.
public struct GeneratedColumn: Sendable, Equatable {
    public let name: String
    /// Result type of the expression. Typically `.int`, `.bitmap`,
    /// or `.bool`. Drives the SQL column type and the InMemory
    /// stored TypedValue case.
    public let type: ColumnType
    public let expression: GeneratedExpression

    public init(name: String, type: ColumnType, expression: GeneratedExpression) {
        self.name = name
        self.type = type
        self.expression = expression
    }
}
