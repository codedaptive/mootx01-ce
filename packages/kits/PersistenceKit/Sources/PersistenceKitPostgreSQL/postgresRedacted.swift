import PersistenceKit

func postgresRedacted(_ error: any Error, _ forms: PostgresSecretForms) -> any Error {
    switch error {
    case let storage as StorageError:
        return storage.redactingPostgresSecrets(forms)
    case is CancellationError:
        return error
    case let InventorySnapshotError.rowLimitExceeded(table, limit):
        return InventorySnapshotError.rowLimitExceeded(table: forms.redact(table), limit: limit)
    case is InventorySnapshotError:
        return error
    default:
        return StorageError.backendError(underlying: forms.redact(String(describing: error)))
    }
}
