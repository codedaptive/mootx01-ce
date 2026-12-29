// EstateKeyLifetimeTests+Disposal.swift
// EstateKeyLifetimeTests: disposeEstateIdentityKey cases (suite declared in EstateKeyLifetimeTests.swift).

import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

extension EstateKeyLifetimeTests {
    /// A store whose delete always fails with one Keychain status. Stands in for
    /// a Keychain that is unreachable, so the disposal surface's rethrow can be
    /// pinned without a real Keychain failure (the injectable store seam, R-217 item 2).
    private struct DeleteFailingIdentityKeyStore: EstateIdentityKeyStore {
        let status: Int32

        func loadPrivateKey(forEstateID estateID: UUID) throws -> Data? { nil }

        func storePrivateKey(_ keyData: Data, forEstateID estateID: UUID) throws {}

        func deletePrivateKey(forEstateID estateID: UUID) throws {
            throw EstateError.keychainError(status: status)
        }
    }

    @Test("disposeEstateIdentityKey treats a missing item as success in memory")
    func disposeEstateIdentityKeyTreatsMissingItemAsSuccess() throws {
        // No key was ever stored for this UUID, so disposal must not throw.
        try GeniusLocusKit.disposeEstateIdentityKey(
            forEstateID: UUID(), store: InMemoryEstateIdentityKeyStore())
    }

    @Test("disposeEstateIdentityKey treats a missing item as success in the Keychain",
          .disabled("R-326: writes the Keychain"))
    func disposeEstateIdentityKeyTreatsMissingKeychainItemAsSuccess() throws {
        // Real Keychain: a fresh UUID has no item. The probe guard records a known
        // issue where this runner's Keychain is unusable.
        guard Self.keychainIdentityUsable() else {
            withKnownIssue("Keychain unusable on this runner; missing-item disposal not verified in the Keychain") {
                Issue.record("Keychain identity store unusable on this runner")
            }
            return
        }
        try GeniusLocusKit.disposeEstateIdentityKey(
            forEstateID: UUID(), store: KeychainEstateIdentityKeyStore())
    }

    @Test("disposeEstateIdentityKey rethrows a store's Keychain error unchanged, never only logs it")
    func disposeEstateIdentityKeyThrowsOnStoreFailure() {
        // -25291 is errSecNotAvailable: the store cannot reach its Keychain.
        let store = DeleteFailingIdentityKeyStore(status: -25291)
        do {
            try GeniusLocusKit.disposeEstateIdentityKey(forEstateID: UUID(), store: store)
            Issue.record("disposeEstateIdentityKey swallowed the store's error; it must throw")
        } catch let error as EstateError {
            #expect(error == .keychainError(status: -25291),
                "the store's keychainError must reach the caller unchanged; got \(error)")
        } catch {
            Issue.record("expected EstateError.keychainError(status: -25291), got \(error)")
        }
    }

    @Test("disposeEstateIdentityKey deletes the stored key and leaves another estate's key untouched")
    func disposeEstateIdentityKeyDeletesStoredKey() throws {
        let store = InMemoryEstateIdentityKeyStore()
        let estateID = UUID()
        let otherID = UUID()
        let key = Data(repeating: 0xA5, count: 32)
        let otherKey = Data(repeating: 0x3C, count: 32)
        try store.storePrivateKey(key, forEstateID: estateID)
        try store.storePrivateKey(otherKey, forEstateID: otherID)

        try GeniusLocusKit.disposeEstateIdentityKey(forEstateID: estateID, store: store)

        #expect(try store.loadPrivateKey(forEstateID: estateID) == nil,
            "the disposed estate's key must be gone from the store")
        #expect(try store.loadPrivateKey(forEstateID: otherID) == otherKey,
            "disposal must not touch another estate's key")
    }

    private final class RecordingIdentityKeyStore: EstateIdentityKeyStore, @unchecked Sendable {
        enum Call: Equatable {
            case load(UUID)
            case store(UUID, Data)
            case delete(UUID)
        }

        private let lock = NSLock()
        private var recordedCalls: [Call] = []

        var calls: [Call] {
            lock.withLock { recordedCalls }
        }

        func loadPrivateKey(forEstateID estateID: UUID) throws -> Data? {
            lock.withLock { recordedCalls.append(.load(estateID)) }
            return nil
        }

        func storePrivateKey(_ keyData: Data, forEstateID estateID: UUID) throws {
            lock.withLock { recordedCalls.append(.store(estateID, keyData)) }
        }

        func deletePrivateKey(forEstateID estateID: UUID) throws {
            lock.withLock { recordedCalls.append(.delete(estateID)) }
        }
    }

    @Test("disposeEstateIdentityKey calls delete exactly once and never loads or stores a key")
    func disposeEstateIdentityKeyDeletesExactlyOnceWithoutLoadingOrStoring() throws {
        let store = RecordingIdentityKeyStore()
        let estateID = UUID()

        try GeniusLocusKit.disposeEstateIdentityKey(forEstateID: estateID, store: store)

        #expect(store.calls == [.delete(estateID)])
    }
}
