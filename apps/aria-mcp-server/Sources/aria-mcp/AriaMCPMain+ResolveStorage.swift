import GeniusLocusKit

extension AriaMCPMain {
    static func resolveStorage(inMemory: Bool, estate: EstateRecord, registered: Bool, frozen: Bool) async -> ResolvedStorage {
        if inMemory {
            return await AriaMCPMain.resolveInMemoryStorage(estate: estate)
        }
        switch estate.backend {
        case .postgresql(let connectionString):
            return await AriaMCPMain.resolvePostgreSQLStorage(
                estate: estate, connectionString: connectionString, frozen: frozen)
        case .sqlite:
            return await AriaMCPMain.resolveSQLiteStorage(estate: estate, registered: registered, frozen: frozen)
        }
    }
}
