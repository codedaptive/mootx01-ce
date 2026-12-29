import Foundation
import os
import MootProductIdentity
import PersistenceKit
import SubstrateTypes

func readErrorKind(_ error: any Error) -> String {
    switch error {
    case StorageError.backendUnavailable: return "backendUnavailable"
    case StorageError.schemaMismatch: return "schemaMismatch"
    case StorageError.migrationFailed: return "migrationFailed"
    case StorageError.storageLayoutRequiresMigration: return "storageLayoutRequiresMigration"
    case StorageError.frozenSchemaRequiresMigration: return "frozenSchemaRequiresMigration"
    case StorageError.constraintViolation: return "constraintViolation"
    case StorageError.poolExhausted: return "poolExhausted"
    case StorageError.transactionConflict: return "transactionConflict"
    case StorageError.transactionEnded: return "transactionEnded"
    case StorageError.typeMismatch: return "typeMismatch"
    case StorageError.rowNotFound: return "rowNotFound"
    case StorageError.duplicateKey: return "duplicateKey"
    case StorageError.invalidQuery: return "invalidQuery"
    case StorageError.appendOnlyViolation: return "appendOnlyViolation"
    case StorageError.backendError: return "backendError"
    case StorageError.corruptStoredValue: return "corruptStoredValue"
    case StorageError.invalidConfiguration: return "invalidConfiguration"
    case StorageError.featureGated: return "featureGated"
    case StorageError.invalidIdentifier: return "invalidIdentifier"
    case StorageError.undeclaredColumn: return "undeclaredColumn"
    case StorageError.sqliteInitializeFailed: return "sqliteInitializeFailed"
    case StorageError.notAPersistenceKitStore: return "notAPersistenceKitStore"
    default: return "unknown"
    }
}
