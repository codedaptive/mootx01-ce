import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

/// Gates for the estate identity-key custody rules (R-219 items 3-4;
/// ESTATEENCRYPTION_SPEC section 8.2 and 8.3).
///
/// A federating open runs one identity step:
///
/// 1. The manifest holds a public key. The stored key must derive to that public
///    key. No stored key is `.absent`; a stored key that derives to another public
///    key is `.mismatch`. Neither case re-mints or writes.
/// 2. The manifest holds no public key (first federating open). A stored key is
///    adopted and its public half written to the manifest. Otherwise a key is
///    minted, stored, and only then is its public half written to the manifest.
///
/// Signing goes through `Estate.signingKey()`, which throws
/// `EstateError.identityKeyUnavailable` carrying the reason. A non-federating or
/// frozen open never touches the identity key store.
///
/// The key store never overwrites: storing a second key for one estate throws
/// `EstateError.identityKeyExists(estateID:)` and keeps the first bytes.
///
/// Storage is in-memory, except the frozen open, which uses SQLite because an
/// in-memory backend has no `openExisting`.
@Suite("EstateIdentityCustodyTests", .scratchDirectory)
struct EstateIdentityCustodyTests {

    // MARK: - Helpers

    func makeStorage() -> InMemoryStorage {
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        return InMemoryStorage(configuration: config)
    }

    let testOwner = OwnerCredentials(ownerIdentifier: "test-owner-custody")

    /// Stands in for "no error" when `body` returns. Only ever returned after
    /// `thrownError` has recorded the issue.
    private struct NoErrorThrown: Error {}

    /// The error `body` throws. When `body` returns normally, records an issue and
    /// returns `NoErrorThrown`, so the assertions that follow fail on their own terms.
    func thrownError<T>(_ body: () async throws -> T) async -> any Error {
        do {
            _ = try await body()
            Issue.record("expected the call to throw, but it returned normally")
            return NoErrorThrown()
        } catch {
            return error
        }
    }

    /// An estate UUID in the port-neutral text form: lowercase, hyphenated (Rust's Display).
    func hyphenatedText(_ id: UUID) -> String {
        id.uuidString.lowercased()
    }
}
