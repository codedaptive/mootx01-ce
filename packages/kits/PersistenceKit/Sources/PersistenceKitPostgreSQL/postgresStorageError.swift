// postgresStorageError.swift
//
// Driver error to StorageError mapping.

import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

func postgresServerStorageError(sqlState: String?, message: String?, tableName: String?) -> StorageError? {
    if let typed = typedPostgresError(sqlState: sqlState, message: message, tableName: tableName) {
        return typed
    }
    guard let sqlState, message != nil || sqlState.hasPrefix("22") || sqlState.hasPrefix("23") else {
        return nil
    }
    return .backendError(underlying: postgresServerErrorText(sqlState: sqlState, message: message ?? ""))
}

func postgresStorageError(_ error: any Error, context: String, sql: String?) -> StorageError {
    if let storage = error as? StorageError { return storage }
    if let psql = error as? PSQLError, let info = psql.serverInfo,
       let mapped = postgresServerStorageError(
           sqlState: info[.sqlState], message: info[.message], tableName: info[.tableName]) {
        return mapped
    }
    let sqlSuffix = sql.map { " sql=\($0)" } ?? ""
    return .backendError(underlying: "\(context): \(error)\(sqlSuffix)")
}
