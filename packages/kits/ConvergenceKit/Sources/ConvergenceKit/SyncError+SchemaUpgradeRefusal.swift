import PersistenceKit

extension SyncError {
    package static func schemaUpgradeRefusal(_ error: any Error, context: String) -> SyncError? {
        switch error {
        case StorageError.frozenSchemaRequiresMigration, StorageError.storageLayoutRequiresMigration:
            return .schemaUpgradeRequired(detail: "\(context): \(error)")
        case StorageError.schemaMismatch:
            return .schemaNewerThanBuild(detail: "\(context): \(error)")
        default:
            return nil
        }
    }
}
