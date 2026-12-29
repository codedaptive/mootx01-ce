import PersistenceKit

extension AriaMCPMain {
    static func charterSeedingWarning(for error: any Error, redactedSecret: String?) -> String {
        "ARIA_MCP warning: default wing seeding failed: \(redactPostgresSecrets("\(error)", connectionString: redactedSecret)) — continuing"
    }
}
