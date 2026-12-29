import GeniusLocusKit

extension AriaMCPMain {
    struct SQLitePathError: Error, CustomStringConvertible {
        let underlying: EstateFormatError
        var description: String { underlying.description }
    }
}
