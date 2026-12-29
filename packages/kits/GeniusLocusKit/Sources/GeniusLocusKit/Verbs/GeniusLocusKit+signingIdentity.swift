import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Return the estate's Ed25519 signing key, validated and cached at open.
    /// A federating open loads or mints the key through the identity key store
    /// (Keychain for durable backends) and validates its public half against the
    /// manifest. No key-store call occurs at signing time.
    ///
    /// Throws `GeniusLocusKitError.invalidManifest` for a non-federating instance
    /// (`notFederating`), a key absent at open (`absent`), or a stored key whose
    /// public half differed from the manifest at open (`mismatch`). The detail
    /// preserves LocusKit's diagnostic verbatim.
    internal func signingIdentity(for estate: LocusKit.Estate) async throws -> Curve25519.Signing.PrivateKey {
        do {
            return try await estate.signingKey()
        } catch let error as LocusKit.EstateError {
            throw GeniusLocusKitError.invalidManifest(
                key: ManifestKey.ed25519PrivateKeyWrapped.rawValue,
                detail: error.description
            )
        }
    }

    /// Return the estate's Ed25519 identity public key in raw-byte form.
    ///
    /// Used as the trust anchor for grant signature verification at the
    /// `federatedRecall` boundary. Trust derives from the
    /// registry — the key material held in-memory by the Estate instance
    /// since `Estate.open` — not from any field in the grant blob itself.
    /// This matches the registered-key pattern in ConvergenceKit
    /// `FederationSyncEngine.pull()`.
    ///
    /// Throws `GeniusLocusKitError.invalidManifest` when this instance is
    /// non-federating (`notFederating`), its key was absent at open (`absent`),
    /// or the stored key did not match the manifest at open (`mismatch`), with
    /// LocusKit's diagnostic preserved verbatim.
    func estateSigningPublicKey(for estate: LocusKit.Estate) async throws -> Data {
        let identity = try await signingIdentity(for: estate)
        return identity.publicKey.rawRepresentation
    }
}
