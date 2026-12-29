import GeniusLocusKit

extension AriaMCPMain {
    struct MigrationRequiredRefusal: Error, Equatable, CustomStringConvertible {
        let path: String
        let cause: MigrationRequiredCause

        var description: String {
            "aria-mcp: cannot open SQLite estate at \"\(path)\": \(cause)"
        }
    }
}
