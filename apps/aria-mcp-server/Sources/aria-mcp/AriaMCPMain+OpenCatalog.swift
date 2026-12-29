import Foundation
import GeniusLocusKit

extension AriaMCPMain {
    static func openCatalog(selecting db: String?, frozen: Bool) -> EstateCatalog {
        do {
            if frozen {
                return try db.map { try EstateCatalog.openFrozen(selecting: $0) } ?? EstateCatalog.openFrozen()
            }
            return try db.map { try EstateCatalog.open(selecting: $0) } ?? EstateCatalog.open()
        } catch {
            fputs("ARIA_MCP fatal: \(error)\n", stderr)
            exit(1)
        }
    }
}
