import EstateEncryption
import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit

#if canImport(Security)
import Security
#endif
#if canImport(LocalAuthentication)
import LocalAuthentication
#endif
#if canImport(PersistenceKitSQLite)
import PersistenceKitSQLite
#endif

extension EstateOpenPosture {

    public static func resolveWithKeyOrigin(for record: EstateRecord) throws
        -> (encryption: EstateEncryptionConfig, posture: Posture, keyOrigin: KeyOrigin?, declaration: EstateManifest.Encryption?)
    {
        #if canImport(Security) && canImport(PersistenceKitSQLite)
        return try resolveWithKeyOrigin(for: record, custody: KeychainEstateKeyCustody())
        #else
        guard case .sqlite = record.backend else {
            throw Error.backendHasNoDatabaseFile(name: record.name, backend: record.backend.kindName)
        }
        let manifest = try manifestEncryption(record)
        return try resolveDeclared(databaseURL: record.databaseURL, registered: record.kind == .registered,
                                   declaration: { manifest }, keyOff: { false })
        #endif
    }

    #if canImport(Security) && canImport(PersistenceKitSQLite)
    static func resolveWithKeyOrigin(for record: EstateRecord, custody: any GLKEstateKeyCustody = KeychainEstateKeyCustody()) throws
        -> (encryption: EstateEncryptionConfig, posture: Posture, keyOrigin: KeyOrigin?, declaration: EstateManifest.Encryption?)
    {
        guard case .sqlite = record.backend else {
            throw Error.backendHasNoDatabaseFile(name: record.name, backend: record.backend.kindName)
        }
        let manifest = try manifestEncryption(record)
        return try resolveDeclared(databaseURL: record.databaseURL, registered: record.kind == .registered,
                                   declaration: { manifest }, keyOff: { false }, custody: custody)
    }
    #endif
}
