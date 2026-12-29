import Foundation

extension ScopeKeyVault {
    // MARK: - Issue

    /// Derive the scope key for a freshly issued grant.
    ///
    /// - Mode 1: derive, retain in the vault, return `nil` (the key
    ///   never leaves custody).
    /// - Mode 2: derive, return to the caller, retain nothing.
    /// - Mode 3 (decay-derived): reconstruct the key from the share
    ///   provider, return it to the caller, retain NOTHING — the no-vault
    ///   guarantee. Reconstruction runs at the grant's issue instant, when
    ///   every share is still valid, so it always succeeds at issue.
    ///
    /// Modes 1, 2, and 4 derive with HKDF-SHA256 (in-repo `GrantHKDF`) over the
    /// estate's Ed25519 identity key's raw bytes as input keying material,
    /// bound to the grant id (and, for modes 2 and 4, the grantee) via the
    /// `info` parameter so two grants never share a scope key. Mode 3's key
    /// comes from the Lagrange reconstruction, not HKDF.
    ///
    /// The parameter is the raw 32-byte Ed25519 private key (not a CryptoKit
    /// type) so this method carries no CryptoKit dependency; the signing op
    /// that produces the grant signature stays in the caller (`GeniusLocusKit.issueGrant`).
    func issue(grant: Grant, identityKeyRawBytes: [UInt8]) throws -> Data? {
        switch grant.custodyMode {
        case .mediated:
            let key = Self.deriveKey(ikm: identityKeyRawBytes, info: Self.info(grantID: grant.id, grantee: nil))
            mediatedKeys[grant.id] = key
            return nil
        case .handedOver:
            let key = Self.deriveKey(ikm: identityKeyRawBytes, info: Self.info(grantID: grant.id, grantee: grant.granteeEstateID))
            return Data(key)
        case .decayDerived(let threshold, let totalShares, let driftRate, _):
            // Seed the reference share provider deterministically from the
            // estate identity key raw bytes and the grant id, so this grant's
            // decay-derived key is reproducible on demand and unique per
            // grant. (The production estate-internal share feed is not yet
            // implemented; this is the conformance reference provider.)
            let seed = Data(identityKeyRawBytes) + Data(grant.id.uuidString.utf8)
            let provider = ReferenceDecayShareProvider(
                threshold: threshold,
                totalShares: totalShares,
                driftRate: driftRate,
                createdAt: grant.issuedAt,
                seed: seed
            )
            let keyBytes = try LagrangeDecayKey.reconstruct(
                threshold: threshold, provider: provider, now: grant.issuedAt
            )
            // Retain nothing: no entry in mediatedKeys. Reads reconstruct
            // from shares until they drift past threshold K.
            return Data(keyBytes)
        case .timeAging:
            // Mode 4: the scope key is derived once and handed to the recipient
            // exactly as mode 2 — the time-aging policy attenuates the
            // *content level* on the recall path, not the key itself. Binding
            // the key to the grantee (like mode 2) keeps a mode-4 key from
            // being usable by any other estate. The vault retains nothing.
            let key = Self.deriveKey(ikm: identityKeyRawBytes, info: Self.info(grantID: grant.id, grantee: grant.granteeEstateID))
            return Data(key)
        }
    }
}
