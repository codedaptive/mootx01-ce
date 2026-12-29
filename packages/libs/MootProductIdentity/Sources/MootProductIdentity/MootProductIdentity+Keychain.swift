// MootProductIdentity+Keychain.swift — the Keychain services and access groups.

extension MootProductIdentity {

    // MARK: Keychain

    /// Keychain coordinates. Services under the vendor root stay as they are:
    /// existing items are keyed by them, and a rename would orphan every user's
    /// key.
    public enum Keychain {
        /// `kSecAttrService` of the per-estate SQLCipher key items. The
        /// account is derived from the estate file path by
        /// `KeychainKeyStore.estateAccount`.
        public static let estateKeyService = vendorRoot
        /// The shared access group the app and a separately spawned server
        /// both read; requires the matching entitlement on a signed build.
        public static let sharedAccessGroup = vendor("shared")
        /// `kSecAttrService` of the per-estate Ed25519 identity key items.
        public static let estateIdentityService = product("estate.identity")
        /// The portable LAN server's credential.
        public static let lanCredentialService = vendor("lan-credential")
        /// The first-party daemon authentication secret.
        public static let daemonAuthService = vendor("daemon-auth")
        /// The daemon helper's custody proof item.
        public static let daemonProofService = vendor("daemon-proof")
        /// The cross-install custody proof item.
        public static let crossInstallCustodyProofService = vendor("cross-install-custody-proof")
        /// Secret-sync key handles and the protected head.
        public static let secretSyncSigningHandleService = vendor("secret-sync.signing-handle")
        public static let secretSyncAgreementHandleService = vendor("secret-sync.agreement-handle")
        public static let secretSyncProtectedHeadService = vendor("secret-sync.protected-head")
        /// The sync tier authorisation items: one service per tier, in the
        /// vendor-root access group the app alone reads.
        public static func syncTierService(_ tier: String) -> String { vendor("sync-tier.\(tier)") }
        /// The access group the sync tier items are stored in (the vendor root).
        public static let syncTierAccessGroup = vendorRoot
        /// The estate-surgery clone recipient key.
        public static let estateSurgeryCloneRecipientService = vendor("estate-surgery.clone-recipient")
    }
}
