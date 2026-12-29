import Foundation

extension UpgradeCommand {
    enum EncryptMigrationOutcome<Migrated> {
        case clearFailed(any Error)
        case keyFailed(any Error, declarationCleared: Bool)
        case migrateFailed(any Error)
        case encrypted(Migrated, recordFailure: (any Error)?)
    }

    static func encryptMigrationInOrder<Key, Migrated>(
        clear: () throws -> Bool,
        provideKey: () throws -> Key,
        migrate: (Key) throws -> Migrated,
        record: () throws -> Void
    ) -> EncryptMigrationOutcome<Migrated> {
        let declarationCleared: Bool
        do { declarationCleared = try clear() } catch { return .clearFailed(error) }
        let key: Key
        do { key = try provideKey() } catch { return .keyFailed(error, declarationCleared: declarationCleared) }
        let migrated: Migrated
        do { migrated = try migrate(key) } catch { return .migrateFailed(error) }
        do { try record() } catch { return .encrypted(migrated, recordFailure: error) }
        return .encrypted(migrated, recordFailure: nil)
    }
}
