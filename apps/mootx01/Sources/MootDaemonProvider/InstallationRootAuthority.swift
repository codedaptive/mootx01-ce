import Foundation
import AriaMCP
import ServingLib

// MARK: - K_install custody
//
// AriaMcpKit's DataProtectionKeychainRootProvider can only READ the
// installation root — its no-SecItemAdd invariant is load-bearing and stays
// intact. The MINT lives here, in the provider, and nowhere else, because
// only the provider can prove the two preconditions a mint requires:
// a positive eligibility judgment and the held exclusive provider lock.
//
// The fatal-vs-absence matrix is the heart of this file:
// errSecMissingEntitlement, corruption, a locked/unavailable Keychain, and a
// read-back disagreement are FATAL — never treated as absence. Only a genuine
// errSecItemNotFound, judged by an eligible shell holding the lock, licenses
// creating the credential. Anything else minting would be how a second,
// competing root is born.

/// Reads — and, under the exact licensed conditions, mints — the installation
/// root in the data-protection Keychain contract.
public struct InstallationRootAuthority: Sendable {

    private let keychain: any KeychainItemAuthority
    private let eligibility: ProviderEligibility
    private let randomBytes: ProviderRandomness

    /// - Parameters:
    ///   - keychain: The injected Keychain seam. Production uses
    ///     `DataProtectionKeychainAuthority`; proofs and tests inject fakes so
    ///     no proof run can ever touch the production credential.
    ///   - eligibility: The positive judgment. Requiring the VALUE (not a
    ///     flag) means an ineligible shell cannot even construct this
    ///     authority.
    ///   - randomBytes: Injected randomness.
    public init(
        keychain: any KeychainItemAuthority,
        eligibility: ProviderEligibility,
        randomBytes: @escaping ProviderRandomness
    ) {
        self.keychain = keychain
        self.eligibility = eligibility
        self.randomBytes = randomBytes
    }

    public func readRoot() throws -> [UInt8]? {
        let result = keychain.copyItem(
            service: ServingProfile.mootx01.keychainService,
            account: ServingProfile.mootx01.keychainAccount,
            accessGroup: eligibility.expandedKeychainGroup
        )
        switch result {
        case .found(let bytes):
            guard bytes.count == FirstPartyAuthProtocol.rootKeyByteCount else {
                throw DaemonProviderError.keychainFatal(.corrupted)
            }
            return bytes
        case .notFound:
            return nil
        case .missingEntitlement:
            throw DaemonProviderError.keychainFatal(.missingEntitlement)
        case .interactionRequired:
            throw DaemonProviderError.keychainFatal(.interactionRequired)
        case .unavailable:
            throw DaemonProviderError.keychainFatal(.unavailable)
        }
    }

    /// Read the root, minting it if — and only if — it is genuinely absent.
    ///
    /// Requires the lock proof: the mint license is eligibility AND lock AND
    /// genuine absence, all three. The lock's layout also matters: a
    /// PRODUCTION Keychain authority is refused outright under a proof-layout (or unspecified) lock proof,
    /// before even the read, so a proof-directory lock can never probe or
    /// mint the production credential. After a mint the item is read back and
    /// compared; disagreement is fatal. An add that reports `duplicate`
    /// re-reads and compares — losing an add race to an item with the same
    /// bytes is fine, to different bytes is `disagreement`.
    ///
    /// - Returns: The root and its provenance.
    /// - Throws: `DaemonProviderError.keychainFatal`.
    public func ensureRoot(lockProof: ProviderLockProof) throws -> InstallationRoot {
        // The proof must be LIVE: a stale proof (its handle already released)
        // must never license a mint.
        try lockProof.validate()
        // the mint license is bound to WHICH layout produced the
        // lock. The production credential authority (marker protocol) may
        // only ever be exercised under the production layout's lock — a
        // proof-context lock satisfying the mint-license conditions against the REAL
        // data-protection Keychain would otherwise license a mint.
        if keychain is ProductionCredentialAuthority,
           lockProof.layoutContext != .production {
            throw DaemonProviderError.keychainFatal(.proofContextRefused)
        }
        if let existing = try readRoot() {
            return InstallationRoot(bytes: existing, provenance: .existing)
        }
        // GENUINE absence, judged by an eligible holder of the exclusive
        // lock — the one licensed mint path in the entire product.
        let minted = randomBytes(FirstPartyAuthProtocol.rootKeyByteCount)
        guard minted.count == FirstPartyAuthProtocol.rootKeyByteCount else {
            // Injected randomness that cannot produce 32 bytes is a broken
            // security primitive, not an absence.
            throw DaemonProviderError.keychainFatal(.unavailable)
        }
        let status = keychain.addItem(
            service: ServingProfile.mootx01.keychainService,
            account: ServingProfile.mootx01.keychainAccount,
            accessGroup: eligibility.expandedKeychainGroup,
            data: minted
        )
        switch status {
        case .added:
            // Read back and compare: a Keychain that stores different bytes
            // than it was handed is lying to someone.
            guard let readBack = try readRoot(),
                  FirstPartyAuthProtocol.constantTimeEquals(readBack, minted) else {
                throw DaemonProviderError.keychainFatal(.disagreement)
            }
            return InstallationRoot(bytes: minted, provenance: .minted)
        case .duplicate:
            // Lost an add race. Under the exclusive lock this should be
            // impossible; judge the survivor rather than assume.
            guard let readBack = try readRoot() else {
                throw DaemonProviderError.keychainFatal(.disagreement)
            }
            if FirstPartyAuthProtocol.constantTimeEquals(readBack, minted) {
                return InstallationRoot(bytes: readBack, provenance: .existing)
            }
            throw DaemonProviderError.keychainFatal(.disagreement)
        case .missingEntitlement:
            throw DaemonProviderError.keychainFatal(.missingEntitlement)
        case .unavailable:
            throw DaemonProviderError.keychainFatal(.unavailable)
        }
    }
}
