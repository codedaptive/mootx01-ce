import Foundation

#if canImport(Security) && canImport(PersistenceKitSQLite)
import MootProductIdentity
import PersistenceKitSQLite

public struct KeychainEstateKeyCustody: GLKEstateKeyCustody {
    public init() {}

    public func probeExistingKey(account: String, accessGroup: String?) throws -> Data? {
        try EstateOpenPosture.probeExistingKey(account: account, accessGroup: accessGroup)
    }

    public func keyItemExists(account: String, accessGroup: String?) throws -> Bool {
        try EstateOpenPosture.keyItemExists(account: account, accessGroup: accessGroup)
    }

    public func loadExistingKey(account: String, accessGroup: String?) throws -> Data? {
        try KeychainKeyStore(service: MootProductIdentity.Keychain.estateKeyService,
                             account: account, accessGroup: accessGroup).loadExistingKey()
    }

    public func loadKey(account: String, accessGroup: String?) throws -> Data {
        try KeychainKeyStore(service: MootProductIdentity.Keychain.estateKeyService,
                             account: account, accessGroup: accessGroup).loadKey()
    }

    public func createFirstKey(account: String, accessGroup: String?) throws -> Data {
        try KeychainKeyStore(service: MootProductIdentity.Keychain.estateKeyService,
                             account: account, accessGroup: accessGroup).createFirstKey()
    }

    public func storeKey(_ key: Data, account: String, accessGroup: String?) throws {
        try KeychainKeyStore(service: MootProductIdentity.Keychain.estateKeyService,
                             account: account, accessGroup: accessGroup).storeKey(key)
    }

    public func deleteKey(account: String, accessGroup: String?) throws {
        try KeychainKeyStore(service: MootProductIdentity.Keychain.estateKeyService,
                             account: account, accessGroup: accessGroup).deleteKey()
    }
}
#endif
