extension SchemaDeclaration {
    package func refuseKitVersionConflict(stored: Int?, declaredTablePresent: Bool) throws {
        if let stored, stored > version {
            throw StorageError.schemaMismatch(expected: version, actual: stored)
        }
        if stored == nil, declaredTablePresent {
            throw StorageError.frozenSchemaRequiresMigration(kitID: kitID, storedVersion: 0, declaredVersion: version)
        }
    }

    package func requireFrozenVersion(_ stored: Int) throws {
        try refuseKitVersionConflict(stored: stored, declaredTablePresent: false)
        if stored < version {
            throw StorageError.frozenSchemaRequiresMigration(kitID: kitID, storedVersion: stored, declaredVersion: version)
        }
    }
}
