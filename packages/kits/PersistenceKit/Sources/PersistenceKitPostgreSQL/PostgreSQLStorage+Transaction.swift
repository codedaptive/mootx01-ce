// PostgreSQLStorage+Transaction.swift
//
// PostgreSQLStorage transactions.

import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLStorage {

    public func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        let caching = rowStore as? CachingRowStore
        let forms = pool.secretForms
        do {
            let result = try await backend.transaction(isolation: isolation) { txn in
                let redacting = PostgreSQLRedactingTransaction(inner: txn, forms: forms)
                do {
                    return try await block(caching?.transactionView(of: redacting) ?? redacting)
                } catch {
                    throw PostgreSQLTransactionBlockFailure(underlying: error)
                }
            }
            await caching?.invalidateAllPresent()
            return result
        } catch let failure as PostgreSQLTransactionBlockFailure {
            await caching?.invalidateAllPresent()
            throw failure.underlying
        } catch {
            await caching?.invalidateAllPresent()
            throw postgresRedacted(error, forms)
        }
    }
}
