// PostgreSQLRowStore.swift
//
// RowStore implementation for PostgreSQL.

import Foundation
import PersistenceKit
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
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

// MARK: - RowStore

final class PostgreSQLRowStore: RowStore, Sendable {
    let backend: PostgreSQLBackend
    let txn: PostgreSQLTransactionContext?

    init(backend: PostgreSQLBackend, txn: PostgreSQLTransactionContext? = nil) {
        self.backend = backend
        self.txn = txn
    }

    func withConnection<T: Sendable>(_ block: @Sendable (PostgresConnection) async throws -> T) async throws -> T {
        // Inside a transaction: its own connection, under its B-2c state.
        if let txn { return try await txn.run(block) }
        let conn = try await backend.pool.acquire()
        // Structured release: release in both paths BEFORE returning
        // so the pool never has a connection in limbo from a detached Task.
        do {
            let result = try await block(conn)
            await backend.pool.release(conn)
            return result
        } catch {
            await backend.pool.release(conn)
            throw error
        }
    }
}
