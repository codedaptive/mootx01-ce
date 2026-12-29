import GeniusLocusKit

extension AriaMCPMain {
    static func isRegisteredOpening(kind: EstateRecordKind, inMemory: Bool) -> Bool {
        kind == .registered && !inMemory
    }
}
