// PostgreSQLPool.swift
//
// PostgreSQL connection pool for one storage's database. PersistenceKit-owned, fixed
// size, configured via EstateConfiguration per Q6. One database is one
// estate (ruling R-10): the pool makes sure the estate schema exists once,
// before its first connection is handed out, and pins every connection's
// search_path to it.

import Foundation
import PersistenceKit
@preconcurrency import PostgresNIO
import NIOPosix
import NIOSSL
import Logging

/// `package` so `PersistenceKitPostgreSQLTestSupport` can reach
/// `parseConnectionString`; nothing outside this package sees the pool.
package actor PostgreSQLPool {
    let connectionString: String
    nonisolated let secretForms: PostgresSecretForms
    let poolSize: Int
    let connectionTimeout: TimeInterval
    private let idleTimeout: TimeInterval
    let estateSchema: String
    var estateSchemaReady = false
    let eventLoopGroup: any EventLoopGroup

    var available: [PostgresConnection] = []
    var inUse: Int = 0
    var waiters: [CheckedContinuation<PostgresConnection, Error>] = []
    var isClosed = false

    init(connectionString: String,
         poolSize: Int,
         connectionTimeout: TimeInterval,
         idleTimeout: TimeInterval,
         estateSchema: String) {
        self.connectionString = connectionString
        self.secretForms = PostgresSecretForms(connectionString: connectionString)
        self.poolSize = poolSize
        self.connectionTimeout = connectionTimeout
        self.idleTimeout = idleTimeout
        self.estateSchema = estateSchema
        self.eventLoopGroup = MultiThreadedEventLoopGroup(numberOfThreads: 1)
    }
}
