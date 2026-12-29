// The only two ways code outside AriaMCP builds a `FirstPartyAuthServer`:
// `init(rootProvider:)` and the root provider protocol are internal. The
// Keychain entry's root always comes from the data-protection Keychain under
// the caller's entitlement, and in a DEBUG build any module can opt into the
// SPI test entry (INTERFACE §14.5).

import AriaMCPWire
import ServingLib

extension FirstPartyAuthServer {

    /// The daemon's entry: for any caller outside AriaMCP, a server whose root
    /// the provider reads from the data-protection Keychain, under the caller's
    /// own entitlement.
    ///
    /// What it does not stop: an entitled in-process caller can read the same
    /// root directly, or build a server on it through this entry. The
    /// descriptor is not checked here; it is trusted as the caller verified it.
    ///
    /// - Parameters:
    ///   - keychainRoot: Reads the installation root. Never mints one.
    ///   - descriptor: The active descriptor. The caller must already have
    ///     verified its MAC.
    ///   - serverName: The dispatcher identity reported at `initialize`.
    ///   - now: Seconds since the Unix epoch.
    ///   - randomBytes: Cryptographic randomness.
    public init(
        keychainRoot: DataProtectionKeychainRootProvider,
        descriptor: FirstPartyDescriptor,
        serverName: String,
        now: @escaping @Sendable () -> UInt64,
        randomBytes: @escaping @Sendable (Int) -> [UInt8]
    ) {
        self.init(
            rootProvider: keychainRoot, descriptor: descriptor, serverName: serverName,
            now: now, randomBytes: randomBytes
        )
    }

    #if DEBUG
    /// The test entry: a server over a fixed in-memory root. It exists only in
    /// DEBUG builds and is SPI. Any debug-build module can opt in with
    /// `@_spi(FirstPartyTestRoot) import AriaMCP`, so the SPI is a visibility
    /// label, not access control. The descriptor is trusted as the caller
    /// verified it.
    ///
    /// - Parameters:
    ///   - testRoot: The installation root, `rootKeyByteCount` bytes.
    ///   - credentialGeneration: The generation the root serves.
    ///   - descriptor: The active descriptor, already verified by the caller.
    ///   - serverName: The dispatcher identity reported at `initialize`.
    ///   - now: Seconds since the Unix epoch.
    ///   - randomBytes: Cryptographic randomness.
    @_spi(FirstPartyTestRoot)
    public init(
        testRoot: [UInt8],
        credentialGeneration: UInt64 = 1,
        descriptor: FirstPartyDescriptor,
        serverName: String,
        now: @escaping @Sendable () -> UInt64,
        randomBytes: @escaping @Sendable (Int) -> [UInt8]
    ) {
        self.init(
            rootProvider: FixedFirstPartyRootProvider(root: testRoot, credentialGeneration: credentialGeneration),
            descriptor: descriptor, serverName: serverName, now: now, randomBytes: randomBytes
        )
    }
    #endif
}
