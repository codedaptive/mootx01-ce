import GeniusLocusKit

extension AriaMCPMain {
    struct PostureMismatchRefusal: Error, Equatable, CustomStringConvertible {
        let path: String
        let mismatch: EstateOpenPosture.PostureMismatch

        var description: String {
            "aria-mcp: cannot open SQLite estate at \"\(path)\": \(mismatch.description)"
        }
    }
}
