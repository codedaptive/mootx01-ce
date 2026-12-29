// StorageTransaction.swift
//
// Transaction protocol for the PersistenceKit storage surface.
// Read-committed default. No nested transactions. No savepoints in the protocol.

import Foundation

public protocol StorageTransaction: Sendable {
    var rowStore: any RowStore { get }
    var blobStore: any BlobStore { get }
    var auditLog: any AuditLog { get }
}
