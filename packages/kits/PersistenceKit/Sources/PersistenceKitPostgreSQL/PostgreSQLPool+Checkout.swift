// PostgreSQLPool+Checkout.swift
//
// PostgreSQLPool acquire, release, discard, close and connection opening.

import Foundation
import PersistenceKit
@preconcurrency import PostgresNIO
import NIOPosix
import NIOSSL
import Logging

extension PostgreSQLPool {
    func acquire() async throws -> PostgresConnection {
        if isClosed {
            throw StorageError.backendUnavailable(reason: "pool closed")
        }
        if let conn = available.popLast() {
            inUse += 1
            return conn
        }
        if inUse < poolSize {
            inUse += 1
            do {
                return try await openConnection()
            } catch {
                inUse -= 1
                throw error
            }
        }
        // Wait for a connection to free up.
        return try await withCheckedThrowingContinuation { cont in
            waiters.append(cont)
            Task { [weak self] in
                try? await Task.sleep(nanoseconds: UInt64(self?.connectionTimeout ?? 5.0) * 1_000_000_000)
                await self?.timeoutWaiter(cont)
            }
        }
    }

    func release(_ connection: PostgresConnection) {
        if isClosed {
            Task { try? await connection.close() }
            inUse -= 1
            return
        }
        if !waiters.isEmpty {
            let w = waiters.removeFirst()
            w.resume(returning: connection)
            return
        }
        available.append(connection)
        inUse -= 1
    }

    /// Take a connection out of service instead of returning it: after a
    /// failed ROLLBACK its transaction state is unknown, and a recycled
    /// connection would run the next borrower's statements inside it. The
    /// slot is freed; a waiting acquirer gets a fresh connection.
    func discard(_ connection: PostgresConnection) async {
        inUse -= 1
        Task { try? await connection.close() }
        guard !isClosed, !waiters.isEmpty else { return }
        let waiter = waiters.removeFirst()
        inUse += 1
        do {
            waiter.resume(returning: try await openConnection())
        } catch {
            inUse -= 1
            waiter.resume(throwing: error)
        }
    }

    func close() async {
        isClosed = true
        for w in waiters {
            w.resume(throwing: StorageError.backendUnavailable(reason: "pool closing"))
        }
        waiters.removeAll()
        for conn in available {
            try? await conn.close()
        }
        available.removeAll()
        try? await eventLoopGroup.shutdownGracefully()
    }

    private func timeoutWaiter(_ cont: CheckedContinuation<PostgresConnection, Error>) {
        if let idx = waiters.firstIndex(where: { withUnsafePointer(to: $0) { p1 in
            withUnsafePointer(to: cont) { p2 in p1 == p2 } } }) {
            waiters.remove(at: idx)
            cont.resume(throwing: StorageError.poolExhausted(timeout: connectionTimeout))
        }
    }

    private func openConnection() async throws -> PostgresConnection {
        let config: PostgresConnection.Configuration
        do {
            config = try Self.parseConnectionString(connectionString)
        } catch {
            throw postgresRedacted(error, secretForms)
        }
        do {
            let conn = try await PostgresConnection.connect(
                on: eventLoopGroup.next(),
                configuration: config,
                id: Int.random(in: 0..<Int.max),
                logger: Logger(label: "storagekit.postgres")
            )
            let lg = Logger(label: "storagekit.postgres")
            do {
                if !estateSchemaReady {
                    try await Self.ensureEstateSchema(estateSchema, on: conn, logger: lg)
                    estateSchemaReady = true
                }
                try await conn.executeSimple("SET search_path TO \(SQLQuoting.identifier(estateSchema)), public", logger: lg)
            } catch {
                try? await conn.close()
                throw error
            }
            return conn
        } catch {
            throw StorageError.backendError(underlying: "PostgreSQL connect failed: " + Self.connectFailureReason(error))
                .redactingPostgresSecrets(secretForms)
        }
    }

    private static func connectFailureReason(_ error: any Error) -> String {
        guard let psqlError = error as? PSQLError else { return "\(error)" }
        if let message = psqlError.serverInfo?[.message] {
            return postgresServerErrorText(sqlState: psqlError.serverInfo?[.sqlState] ?? "", message: message)
        }
        let code = String(describing: psqlError.code)
        guard let underlying = psqlError.underlying else { return code }
        return code + ": " + String(describing: underlying)
    }
}
