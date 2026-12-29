// EstateKeyCustody+Keys.swift
//
// The key steps of EstateKeyCustody: the key a new SQLite estate is created
// under, and the host's start step.

import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory

extension EstateKeyCustody {
    func keyForNewEstate(posture: NewEstatePosture) throws -> Data? {
        switch posture {
        case .off, .plaintext:
            return nil
        case .encrypted:
            guard let store = makeStore(service, keyDirectory) else {
                throw AdminError.estateKeyUnavailable(detail: Self.noKeychainReason)
            }
            do {
                return try store.loadOrCreateKey(inDirectory: keyDirectory)
            } catch {
                throw AdminError.estateKeyUnavailable(detail: Self.reason(of: error))
            }
        }
    }

    func prepareForStart(posture: NewEstatePosture) throws {
        do {
            switch posture {
            case .off:
                return
            case .encrypted:
                guard let store = makeStore(service, keyDirectory) else {
                    throw StorageError.backendUnavailable(reason: Self.noKeychainReason)
                }
                _ = try store.loadOrCreateKey(inDirectory: keyDirectory)
            case .plaintext:
                _ = try makeStore(service, keyDirectory)?.loadExistingKey()
            }
        } catch {
            throw Self.startError(error, directory: directory)
        }
    }

    /// Why an encrypted estate cannot be made where there is no Keychain.
    private static let noKeychainReason = "this platform has no Keychain to hold the estate key"
}
