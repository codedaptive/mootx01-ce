import GeniusLocusKit

extension AriaMCPMain {
    static func reportEncryptionPending(_ pending: () throws -> Bool, warn: (String) -> Void) {
        do {
            if try pending() {
                warn("ARIA_MCP warning: \(EstateOpenPosture.encryptionPendingNotice)")
            }
        } catch {
            warn("ARIA_MCP warning: encryption pending check unavailable: \(error)")
        }
    }
}
