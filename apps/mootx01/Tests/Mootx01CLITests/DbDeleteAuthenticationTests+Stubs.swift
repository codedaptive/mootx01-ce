// DbDeleteAuthenticationTests+Stubs.swift
//
// The stub unlock authority, stub errors and touch-recording identity-key store
// shared by the db delete authentication suite's files.

#if os(macOS)
import ArgumentParser
import AriaMCP
import Darwin
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
import LocusKit
import MootInstallerCore
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

/// An authority that answers with a fixed verdict and counts its calls.
final class StubAuthority: UnlockAuthority, @unchecked Sendable {
    enum Verdict { case allow, deny, fail }
    private let verdict: Verdict
    private let lock = NSLock()
    private var calls: [SensitivityTier] = []

    init(_ verdict: Verdict) { self.verdict = verdict }

    var requestedTiers: [SensitivityTier] { lock.withLock { calls } }

    func requestApproval(tier: SensitivityTier, reason: String) async throws -> Bool {
        lock.withLock { calls.append(tier) }
        switch verdict {
        case .allow: return true
        case .deny: return false
        case .fail: throw UnlockAuthorityError.evaluationFailed("stub failure")
        }
    }
}

/// The error a stubbed identity-key disposal throws. Its text is the
/// `<errors>` the failure line quotes.
enum IdentityStubError: Error, CustomStringConvertible {
    case refused
    var description: String { "stub Keychain refusal" }
}

/// The error a stubbed estate-UUID read throws. Its text is the `<cause>` the
/// warning line quotes.
enum UnreadableStub: Error, CustomStringConvertible {
    case unreadable
    var description: String { "stub unreadable database" }
}

/// Records every call it receives and refuses each one, so a test can prove a
/// code path never reached the identity-key store.
final class TouchRecordingIdentityKeyStore: EstateIdentityKeyStore, @unchecked Sendable {
    private enum Touched: Error { case touched }
    private let lock = NSLock()
    private var recorded: [String] = []

    var calls: [String] { lock.withLock { recorded } }

    func loadPrivateKey(forEstateID estateID: UUID) throws -> Data? {
        lock.withLock { recorded.append("load:\(estateID.uuidString)") }
        throw Touched.touched
    }

    func storePrivateKey(_ keyData: Data, forEstateID estateID: UUID) throws {
        lock.withLock { recorded.append("store:\(estateID.uuidString)") }
        throw Touched.touched
    }

    func deletePrivateKey(forEstateID estateID: UUID) throws {
        lock.withLock { recorded.append("delete:\(estateID.uuidString)") }
        throw Touched.touched
    }
}

#endif
