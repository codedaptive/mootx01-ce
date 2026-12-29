import Foundation
@testable import GeniusLocusKit

#if os(macOS) && canImport(Security) && canImport(LocalAuthentication)
final class RecordingEstateCustody: GLKEstateKeyCustody,@unchecked Sendable {
    let backing = InMemoryEstateKeyCustody()
    private let lock = NSLock()
    private var count = 0
    var calls: Int { lock.withLock { count } }
    func reset() { lock.withLock { count = 0 } }
    private func record() { lock.withLock { count += 1 } }

    func probeExistingKey(account: String, accessGroup: String?) throws -> Data? {
        record()
        return try backing.probeExistingKey(account: account, accessGroup: accessGroup)
    }
    func keyItemExists(account: String, accessGroup: String?) throws -> Bool {
        record()
        return try backing.keyItemExists(account: account, accessGroup: accessGroup)
    }
    func loadExistingKey(account: String, accessGroup: String?) throws -> Data? {
        record()
        return try backing.loadExistingKey(account: account, accessGroup: accessGroup)
    }
    func loadKey(account: String, accessGroup: String?) throws -> Data {
        record()
        return try backing.loadKey(account: account, accessGroup: accessGroup)
    }
    func createFirstKey(account: String, accessGroup: String?) throws -> Data {
        record()
        return try backing.createFirstKey(account: account, accessGroup: accessGroup)
    }
    func storeKey(_ key: Data, account: String, accessGroup: String?) throws {
        record()
        try backing.storeKey(key, account: account, accessGroup: accessGroup)
    }
    func deleteKey(account: String, accessGroup: String?) throws {
        record()
        try backing.deleteKey(account: account, accessGroup: accessGroup)
    }
}
#endif
