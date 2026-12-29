import PersistenceKit
import PersistenceKitConformance

func openExistingLegacySetup(version: Int) -> SchemaDeclaration {
    let hops = [
        Migration(fromVersion: 0, toVersion: 1, operations: [
            .custom(sqlite: openExistingCreateLegacy, postgresql: openExistingCreateLegacy),
        ]),
        Migration(fromVersion: 1, toVersion: 2, operations: [
            .custom(sqlite: openExistingSeedLegacy, postgresql: openExistingSeedLegacy),
        ]),
        Migration(fromVersion: 2, toVersion: 3, operations: []),
    ]
    return SchemaDeclaration(
        kitID: "legacy", version: version, tables: [],
        migrations: hops.filter { $0.toVersion <= version })
}
