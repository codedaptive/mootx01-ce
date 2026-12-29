import Foundation
@testable import GeniusLocusKit

/// Custody whose key for one account is present but fails to read in every
/// group. Every other operation goes to `backing`.
final class UnreadableEstateKeyCustody: GLKEstateKeyCustody {
    private let backing: InMemoryEstateKeyCustody
    private let unreadableAccount: String

    init(backing: InMemoryEstateKeyCustody, unreadableAccount: String) {
        self.backing = backing
        self.unreadableAccount = unreadableAccount
    }

    func probeExistingKey(account: String, accessGroup: String?) throws -> Data? {
        if account == unreadableAccount { throw EstateOpenPosture.Error.malformedKey(count: 3) }
        return try backing.probeExistingKey(account: account, accessGroup: accessGroup)
    }
    func keyItemExists(account: String, accessGroup: String?) throws -> Bool {
        try backing.keyItemExists(account: account, accessGroup: accessGroup)
    }
    func loadExistingKey(account: String, accessGroup: String?) throws -> Data? {
        try backing.loadExistingKey(account: account, accessGroup: accessGroup)
    }
    func loadKey(account: String, accessGroup: String?) throws -> Data {
        try backing.loadKey(account: account, accessGroup: accessGroup)
    }
    func createFirstKey(account: String, accessGroup: String?) throws -> Data {
        try backing.createFirstKey(account: account, accessGroup: accessGroup)
    }
    func storeKey(_ key: Data, account: String, accessGroup: String?) throws {
        try backing.storeKey(key, account: account, accessGroup: accessGroup)
    }
    func deleteKey(account: String, accessGroup: String?) throws {
        try backing.deleteKey(account: account, accessGroup: accessGroup)
    }
}
