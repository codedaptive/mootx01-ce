import Foundation
import PersistenceKit

extension EstateOpenPosture {

    public static func resolve(for record: EstateRecord) throws
        -> (encryption: EstateEncryptionConfig, posture: Posture, declaration: EstateManifest.Encryption?)
    {
        let resolved = try resolveWithKeyOrigin(for: record)
        return (resolved.encryption, resolved.posture, resolved.declaration)
    }

    #if canImport(Security) && canImport(PersistenceKitSQLite)
    static func resolve(for record: EstateRecord, custody: any GLKEstateKeyCustody = KeychainEstateKeyCustody()) throws
        -> (encryption: EstateEncryptionConfig, posture: Posture, declaration: EstateManifest.Encryption?)
    {
        let resolved = try resolveWithKeyOrigin(for: record, custody: custody)
        return (resolved.encryption, resolved.posture, resolved.declaration)
    }
    #endif

    public static func resolve(databaseURL: URL, registered: Bool, manifest: EstateManifest.Encryption?) throws
        -> (encryption: EstateEncryptionConfig, posture: Posture, declaration: EstateManifest.Encryption?)
    {
        let resolved = try resolveWithKeyOrigin(databaseURL: databaseURL, registered: registered, manifest: manifest)
        return (resolved.encryption, resolved.posture, resolved.declaration)
    }

    #if canImport(Security) && canImport(PersistenceKitSQLite)
    static func resolve(databaseURL: URL, registered: Bool, manifest: EstateManifest.Encryption?,
                        custody: any GLKEstateKeyCustody = KeychainEstateKeyCustody()) throws
        -> (encryption: EstateEncryptionConfig, posture: Posture, declaration: EstateManifest.Encryption?)
    {
        let resolved = try resolveWithKeyOrigin(databaseURL: databaseURL, registered: registered,
                                                manifest: manifest, custody: custody)
        return (resolved.encryption, resolved.posture, resolved.declaration)
    }
    #endif
}
