import GeniusLocusKit
import PersistenceKit

extension AriaMCPMain {
    struct ResolvedStorage {
        let storage: any Storage
        let formatStep: FormatStep
        let newEstateEncryption: (encryption: EstateManifest.Encryption, declaration: EstateManifest.Encryption?)?
        let redactedSecret: String?
    }
}
