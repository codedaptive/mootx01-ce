import Foundation
import AriaMCP
import GeniusLocusKit
import PersistenceKit

extension AriaMCPMain {
    static func resolvePostgreSQLStorage(
        estate: EstateRecord, connectionString: String, frozen: Bool
    ) async -> ResolvedStorage {
        if let refusal = AriaMCPMain.frozenPostgreSQLRefusal(frozen: frozen, backend: estate.backend) {
            fputs("\(refusal)\n", stderr)
            exit(1)
        }
        let redactedSecret: String? = connectionString
        let host = URL(string: connectionString)?.host ?? "configured"
        Logging.stderr.log("ARIA_MCP starting (estate: \(estate.name) [\(estate.kind.rawValue)], PostgreSQL backend: \(host))")
        let storage: any Storage = AriaMCPMain.postgreSQLStorage(connectionString: connectionString)
        do {
            return ResolvedStorage(
                storage: storage, formatStep: try await AriaMCPMain.formatStep(classifying: storage),
                newEstateEncryption: nil, redactedSecret: redactedSecret)
        } catch {
            fputs("ARIA_MCP fatal: \(redactPostgresSecrets("\(error)", connectionString: redactedSecret))\n", stderr)
            exit(1)
        }
    }
}
