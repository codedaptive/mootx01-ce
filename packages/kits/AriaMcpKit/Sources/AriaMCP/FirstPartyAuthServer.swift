// FirstPartyAuthServer.swift
import AriaMCPWire
import Foundation
import ServingLib

// MARK: - First-party authenticated wire — the server lane
//
// The daemon side of the first-party lane, everything it needs that is not pure
// algebra: the strict request parser (`StrictHTTPParser`), the root-credential
// contract (`FirstPartyRootProviding`), and this actor's bounded challenge and
// session tables and the middleware that must run before any JSON is parsed or
// any request dispatched (the `FirstPartyAuthServer+<Concern>.swift` extensions).
//
// SERVED ONLY WHEN CONSTRUCTED. Nothing here is reachable unless a caller
// constructs a `FirstPartyAuthServer` and hands it to `HTTPServer`, whose
// `firstPartyAuth` parameter defaults to `nil`. AriaResident's daemon passes
// none, so it does not serve this lane. mootx01's community resident daemon
// (CommunityResidentMain.swift) does, in production, with the Data Protection
// Keychain root provider; mootx01's daemon contract host does, with a fixed
// test root.
//
// NO PRODUCTION ROOT IS EVER MINTED HERE. Minting needs an exclusive provider
// lock this lane does not have; without one it would create a credential with
// no owner and no arbiter. The reader in DataProtectionKeychainRootProvider.swift
// can only READ, and every failure mode — missing entitlement, missing item,
// malformed length, a synchronizable item, any Keychain error — is fatal. None
// of them is ever treated as ordinary absence, because "absent" is exactly the
// answer that would tempt a caller to create one.

// MARK: - The server

/// The daemon-side first-party authenticator: bounded challenge and session
/// tables, the pre-parse middleware, and response sealing.
///
/// An actor because the tables are mutable shared state reached from every
/// connection's task. Clock and randomness are INJECTED — a security test that
/// cannot control expiry or nonces is a test that cannot exercise expiry or
/// replay, and `Date()` inside an engine is forbidden by the project's
/// determinism rule besides.
public actor FirstPartyAuthServer {

    /// Internal so the extensions in sibling files can read it; never public.
    let rootProvider: any FirstPartyRootProviding
    /// The active, MAC-verified descriptor this server authenticates against.
    var descriptor: FirstPartyDescriptor
    var descriptorDigest: [UInt8]

    /// Seconds since the Unix epoch. Injected.
    let now: @Sendable () -> UInt64
    /// Cryptographic randomness. Injected.
    let randomBytes: @Sendable (Int) -> [UInt8]

    var challenges: [[UInt8]: FirstPartyChallenge] = [:]
    var sessions: [[UInt8]: FirstPartySession] = [:]

    /// The dispatcher identity reported at `initialize` on this lane.
    ///
    /// COMPUTED from the descriptor currently in force, not captured at init,
    /// so `initialize` cannot advertise a generation pair that
    /// `republish(descriptor:)` has since replaced. Being actor-isolated is what
    /// makes staleness impossible rather than merely unlikely.
    public var identity: FirstPartyServerIdentity {
        FirstPartyServerIdentity(verifiedDescriptor: descriptor, serverName: serverName)
    }

    /// The dispatcher name reported at `initialize`.
    private let serverName: String

    /// Set by the first `managerLaneCapability()` call, success or not.
    /// Internal so the manager-lane extension can set it; never public.
    var managerLaneCapabilityIssued = false

    /// Build a first-party authenticator over any root provider. Internal to
    /// AriaMCP: code outside the module uses the two entries in
    /// `FirstPartyAuthServer+Entries.swift`.
    ///
    /// - Parameters:
    ///   - rootProvider: Supplies the installation root. Never mints one.
    ///   - descriptor: The active descriptor. The caller must already have
    ///     verified its MAC.
    ///   - serverName: The dispatcher identity reported at `initialize`.
    ///   - now: Seconds since the Unix epoch.
    ///   - randomBytes: Cryptographic randomness.
    init(
        rootProvider: any FirstPartyRootProviding,
        descriptor: FirstPartyDescriptor,
        serverName: String,
        now: @escaping @Sendable () -> UInt64,
        randomBytes: @escaping @Sendable (Int) -> [UInt8]
    ) {
        self.rootProvider = rootProvider
        self.descriptor = descriptor
        self.descriptorDigest = descriptor.digest(profile: .mootx01)
        self.now = now
        self.randomBytes = randomBytes
        self.serverName = serverName
    }
}
