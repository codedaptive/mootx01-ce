import Foundation
import AriaMCP
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory

extension AriaMCPMain {
    static func resolveInMemoryStorage(estate: EstateRecord) async -> ResolvedStorage {
        Logging.stderr.log("ARIA_MCP starting (estate: \(estate.name) [\(estate.kind.rawValue)], IN-MEMORY backend — exists only for this process; served transient: no federation, no charters)")
        let storage: any Storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        do {
            return ResolvedStorage(
                storage: storage, formatStep: try await AriaMCPMain.formatStep(classifying: storage),
                newEstateEncryption: nil, redactedSecret: nil)
        } catch {
            fputs("ARIA_MCP fatal: \(error)\n", stderr)
            exit(1)
        }
    }
}
