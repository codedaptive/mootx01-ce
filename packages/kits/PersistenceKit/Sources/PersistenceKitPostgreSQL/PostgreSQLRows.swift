import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

package struct PostgreSQLRows: AsyncSequence {
    package typealias Element = PostgresRow

    let base: PostgresRowSequence
    let sql: String

    package struct AsyncIterator: AsyncIteratorProtocol {
        var base: PostgresRowSequence.AsyncIterator
        let sql: String

        package mutating func next() async throws -> PostgresRow? {
            do {
                return try await base.next()
            } catch let cancelled as CancellationError {
                PostgreSQLTransactionState.current?.markStatementFailed(
                    StorageError.backendError(underlying: "PG query cancelled while rows streamed sql=\(sql)"))
                throw cancelled
            } catch {
                let failure = postgresStorageError(error, context: "PG query failed while rows streamed", sql: sql)
                PostgreSQLTransactionState.current?.markStatementFailed(failure)
                throw failure
            }
        }
    }

    package func makeAsyncIterator() -> AsyncIterator {
        AsyncIterator(base: base.makeAsyncIterator(), sql: sql)
    }
}
