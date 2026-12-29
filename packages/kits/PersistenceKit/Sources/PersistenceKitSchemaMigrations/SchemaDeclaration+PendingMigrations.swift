import PersistenceKit

extension SchemaDeclaration {
    func pendingMigrations(atStoredVersion current: Int) throws -> [Migration] {
        guard current < version else { return [] }
        if ladderHasHole(atStoredVersion: current) {
            throw ladderHoleError(atStoredVersion: current)
        }
        return migrations
            .filter { $0.fromVersion >= current && $0.toVersion <= version }
            .sorted(by: { $0.fromVersion < $1.fromVersion })
    }
}
