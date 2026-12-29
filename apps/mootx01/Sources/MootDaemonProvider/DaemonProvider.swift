import Foundation
import AriaMCP

// MARK: - The provider orchestrator
//
// One actor owns the activation pipeline and enforces its order:
//
//   eligibility → root resolution → hygiene → EXCLUSIVE LOCK → K_install →
//   generations → injected estate open → bind readback → descriptor publish
//
// Everything left of the lock performs no side effect; everything right of it
// happens only while the lock is held. The race loser exits at the lock with
// zero authority callbacks — a property the tests prove with counting fakes
// and the live proof re-proves across two signed processes.

/// The provider orchestrator.
public actor DaemonProvider {

    let configuration: DaemonProviderConfiguration
    let readback: any EntitlementReadback
    let resolver: any ProviderRootResolving
    let keychain: any KeychainItemAuthority
    let estate: any EstateLifecycleAuthority
    let bind: any BindAuthority
    let sessions: any SessionRevocationAuthority
    let clock: ProviderClock
    let randomBytes: ProviderRandomness

    /// The held lock while active.
    var lockHandle: ProviderLockHandle?
    /// The last activation, while active.
    var activation: ProviderActivation?
    /// The resolved layout, while active.
    var layout: ProviderRootLayout?
    /// The validated installation root, while active. Held in-actor only;
    /// never logged, never serialized.
    var installationRoot: [UInt8]?

    public init(
        configuration: DaemonProviderConfiguration,
        readback: any EntitlementReadback,
        resolver: any ProviderRootResolving,
        keychain: any KeychainItemAuthority,
        estate: any EstateLifecycleAuthority,
        bind: any BindAuthority,
        sessions: any SessionRevocationAuthority,
        clock: @escaping ProviderClock,
        randomBytes: @escaping ProviderRandomness
    ) {
        self.configuration = configuration
        self.readback = readback
        self.resolver = resolver
        self.keychain = keychain
        self.estate = estate
        self.bind = bind
        self.sessions = sessions
        self.clock = clock
        self.randomBytes = randomBytes
    }
}
