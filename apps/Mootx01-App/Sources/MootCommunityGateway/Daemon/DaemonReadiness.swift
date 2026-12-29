// Kept over 150 lines: connect() and its publish fence read and write the actor's
// private caller, state, generation and high-water stored properties.
// macOS-only: SecCode and ServiceManagement APIs are absent from the iOS SDK. iOS is
// embedded-only (EstatePlatformCapability.embeddedOnly) and has no resident provider,
// so it must not compile daemon-readiness code. The whole file is guarded.
#if os(macOS)
import AriaMCPWire
import ServingLib
import Foundation

// MARK: - Daemon readiness
//
// "Ready" means a client may hand real estate work to a resident daemon.
//
// The tempting definition — something is listening on the port — is the one
// this file exists to refuse. A listening socket proves that a process bound an
// address. It does not prove the process is the daemon this client contracted
// with, that it owns the estate the client means, that it speaks a protocol
// version the client understands, or that it knows who is asking.
//
// Readiness is the conjunction of these gates, in order:
//
//   1. A published descriptor exists and is COMPATIBLE (provider, service,
//      revision, protocol, loopback endpoint, capabilities).
//   2. The transport is AUTHENTICATED: an `AuthenticatedDaemonTransport` with a
//      non-empty session identifier — a positive assertion by the
//      authenticator, not the absence of a rejection.
//   3. The MCP `initialize` HANDSHAKE agrees, and the responding daemon reports
//      BOTH its instance identifier and its estate identifier matching the
//      descriptor. A compatible
//      descriptor says which daemon and which estate a client expects; without
//      this step nothing forces the process that actually answered to be that
//      daemon holding that estate.
//   4. `notifications/initialized` completes the MCP lifecycle.
//   5. `ping` SUCCEEDS — the dispatcher is serving, not merely accepting.
//
// Every gate fails closed. No fallback to an unauthenticated transport, no
// protocol downgrade, no partial-readiness state.
//
// CONCURRENCY. `connect()` suspends at every gate, so two callers can interleave
// inside this actor. Each attempt therefore takes a generation token, and only
// an attempt still holding the current token may publish state or a caller.
// A stale attempt — one that started earlier and finished later — computes its
// outcome and discards it. Without this an old attempt's `.authenticationFailed`
// could erase a newer attempt's live caller, or an old success could install a
// caller for a daemon the client has already moved on from.
//
// CRYPTOGRAPHIC BINDING. Gates 2 and 3 are bound by PROOF when the
// authenticator is `FirstPartyDaemonAuthenticator`. That authenticator verifies
// the descriptor's MAC under the shared installation root before it sends any
// traffic, completes an HKDF mutual challenge/establish handshake, and returns a
// transport that MACs every request and verifies every response MAC before the
// body is parsed. The identifiers the daemon reports at `initialize` are
// therefore checked against a descriptor already proved authentic, rather than
// against a claim any process holding the port could have made.
//
// Readiness itself stays authenticator-agnostic: it requires a positive
// `AuthenticatedDaemonTransport` and does not inspect how the proof was
// obtained. That is what lets a test inject a stub while production supplies the
// real handshake, and it is why the type of the transport — not a flag — is the
// evidence.
//
// This layer does not mint an installation root, publish a descriptor, migrate
// storage, or elect a provider. Those daemon-owner responsibilities must finish
// before this client can observe a descriptor; absence remains `.unavailable`.


/// Runs the readiness gates and owns the caller they produce.
public actor DaemonReadiness {

    /// Reads the daemon's published descriptor and its companion version vector.
    ///
    /// Returns nil when no descriptor exists; throws when one exists but cannot
    /// be decoded. Both cases map to `.unavailable`. Returns a pair so the vector
    /// travels beside the descriptor rather than inside it, keeping
    /// `DaemonDescriptor` at its current field set.
    ///
    /// The vector is `nil` when the record carries none; a schema-3 descriptor
    /// always supplies one.
    public typealias DescriptorLoader = () async throws -> (DaemonDescriptor, ProviderVersionVector?)?

    /// Establishes an authenticated session. Throwing is the only way to say
    /// "no": no return value means unauthenticated. The vector companion is
    /// passed alongside the descriptor so the authenticator can verify the
    /// schema-3 MAC without reaching back into global state.
    public typealias Authenticator = (DaemonDescriptor, ProviderVersionVector?) async throws -> AuthenticatedDaemonTransport

    private let policy: DaemonCompatibilityPolicy
    private let loadDescriptor: DescriptorLoader
    private let authenticate: Authenticator
    private let requiredFirstPartyProvider: FirstPartyProviderClientContract?
    private let restrictsRecallToExportable: Bool

    /// The caller from the last attempt that published a `.ready` outcome.
    /// Cleared synchronously at every attempt entry: while a `connect()` is in
    /// flight there is no caller, because the previous one is exactly what the
    /// attempt is re-validating.
    private var caller: MootCaller?

    /// The published outcome. `.unavailable` before the first attempt and at
    /// each attempt entry, until the attempt publishes.
    public private(set) var state: DaemonReadinessState = .unavailable

    /// Incremented once per attempt. An attempt may publish only while its
    /// token still equals this value.
    private var generation: UInt64 = 0

    /// Highest credential and descriptor generation this checker has ACTED ON.
    ///
    /// Monotonicity is a property of a SEQUENCE of descriptors, so it cannot be
    /// judged from any single record — something has to remember. This actor is
    /// that something: a descriptor that moves either generation backwards is a
    /// stale or replayed record and is refused before authentication is even
    /// attempted.
    ///
    /// **Scope, stated precisely.** This high-water lives in memory and lasts as
    /// long as this actor. It defeats replay WITHIN a session of the app: a
    /// rotated-then-rolled-back descriptor, or a stale file restored underneath
    /// a running client. It does NOT survive an app restart, because there is
    /// nowhere trustworthy to persist it yet; a durable high-water has to live
    /// beside the provider lock. A restarted app therefore accepts whatever
    /// generation it first sees. That gap is deliberate and bounded, not an oversight.
    private var lastCredentialGeneration: UInt64?
    private var lastDescriptorGeneration: UInt64?

    /// The first estate admitted by this runtime. A later reconnect may rotate
    /// daemon instances and credentials, but it may not silently retarget the
    /// process to another estate or service.
    private var boundEstateIdentifier: UUID?
    private var boundServiceIdentifier: String?

    /// Build a readiness checker.
    ///
    /// - Parameters:
    ///   - policy: The compatibility gate. Defaults to the shipped contract.
    ///   - loadDescriptor: Reads the daemon's published descriptor. Handed over
    ///     to this actor; the caller keeps no reference to what it captured.
    ///   - authenticate: Establishes an authenticated session, on the same terms.
    public init(
        policy: DaemonCompatibilityPolicy = .current,
        requiredFirstPartyProvider: FirstPartyProviderClientContract? = nil,
        restrictsRecallToExportable: Bool = false,
        loadDescriptor: sending @escaping DescriptorLoader,
        authenticate: sending @escaping Authenticator
    ) {
        self.policy = policy
        self.requiredFirstPartyProvider = requiredFirstPartyProvider
        self.restrictsRecallToExportable = restrictsRecallToExportable
        self.loadDescriptor = loadDescriptor
        self.authenticate = authenticate
    }

    /// The caller for the resident daemon, or nil when it is not ready.
    public func callerIfReady() -> MootCaller? { caller }

    /// Run every readiness gate and, if this attempt is still the current one,
    /// publish its outcome.
    ///
    /// Safe to call concurrently. Each call takes a generation token; a call
    /// overtaken by a later one returns `.superseded` and changes nothing.
    ///
    /// - Returns: This attempt's outcome, or `.superseded`.
    public func connect() async -> DaemonReadinessState {
        generation &+= 1
        let token = generation
        // Clear the published caller SYNCHRONOUSLY, before this attempt's
        // first suspension. A reconnect exists
        // because the previous outcome is in doubt — the daemon may have
        // exited or rotated — so handing out the prior caller during any of
        // the awaits below would route real estate work to a daemon this
        // client is actively re-validating. Every attempt therefore starts
        // from "nothing published": an attempt that ends unavailable,
        // incompatible, failed, superseded, or cancelled exposes no prior
        // caller, and only a full pass through every gate republishes one.
        // The generation token still fences publishes, so a stale completion
        // can neither clear nor reinstall state belonging to a newer attempt.
        caller = nil
        state = .unavailable

        // Gate 1: a descriptor exists and this client contracts with it.
        let descriptor: DaemonDescriptor
        let vector: ProviderVersionVector?
        do {
            guard let loaded = try await loadDescriptor() else { return publish(.unavailable, token: token) }
            (descriptor, vector) = loaded
        } catch {
            return publish(.unavailable, token: token)
        }
        guard isCurrent(token) else { return .superseded }
        // The compatibility verdict is mapped rather than collapsed. A version
        // outside the supported range is not the same condition as a malformed
        // or hostile descriptor, and telling the user "incompatible" when the
        // real answer is "update the daemon" is a readiness state that lies by
        // omission.
        //
        // The vector-aware, generation-aware overload is used: it supplies both
        // the monotonicity history and the schema-3 4-axis vector check.
        switch policy.evaluate(
            descriptor,
            vector: vector,
            lastCredentialGeneration: lastCredentialGeneration,
            lastDescriptorGeneration: lastDescriptorGeneration
        ) {
        case .compatible:
            break
        case .updateDaemonRequired(let found, let minimum):
            return publish(.updateDaemonRequired(found: found, minimum: minimum), token: token)
        case .updateAppRequired(let found, let maximumExclusive):
            return publish(
                .updateAppRequired(found: found, maximumExclusive: maximumExclusive), token: token
            )
        case .invalidDescriptor, .missingCapabilities, .vectorIncompatible:
            // Vector incompatibility maps to .incompatible — the caller should
            // check DaemonCompatibilityPolicy directly for a detailed verdict
            // if it needs to distinguish the axis that closed.
            return publish(.incompatible, token: token)
        }
        if let boundEstateIdentifier,
           descriptor.estateIdentifier != boundEstateIdentifier {
            return publish(.incompatible, token: token)
        }
        if let boundServiceIdentifier,
           descriptor.serviceIdentifier != boundServiceIdentifier {
            return publish(.incompatible, token: token)
        }

        // Gate 2: an authenticated session. Reached only for a descriptor the
        // policy already accepted, so an untrusted provider never sees a
        // credential attempt. The vector is passed through so the authenticator
        // can verify the schema-3 MAC without re-fetching the descriptor.
        let authenticated: AuthenticatedDaemonTransport
        do {
            authenticated = try await authenticate(descriptor, vector)
        } catch {
            return publish(.authenticationFailed, token: token)
        }
        guard isCurrent(token) else { return .superseded }
        guard !authenticated.sessionIdentifier.isEmpty else {
            return publish(.authenticationFailed, token: token)
        }

        // Gates 3-5 need a caller to send over; it stays local to this attempt
        // until every gate has passed AND this attempt is still current.
        // The identity comes from the descriptor, whose MAC was verified under
        // the shared installation root before any traffic was sent. Gate 3
        // (`DaemonReadiness+Handshake.swift`) then requires the daemon's own handshake to report the same
        // estate, so a caller only escapes this scope naming an estate that was
        // both signed for and agreed to.
        let bootstrap = MootCaller(
            transport: authenticated,
            serverName: DaemonContract.serverName,
            estateIdentity: .daemon(
                estate: descriptor.estateIdentifier,
                service: descriptor.serviceIdentifier
            )
        )
        if restrictsRecallToExportable {
            guard await Self.restrictRecallToExportable(bootstrap) else {
                return publish(.authenticationFailed, token: token)
            }
        }
        let handshake = await Self.handshakeAgrees(
            bootstrap,
            with: descriptor,
            requiredFirstPartyProvider: requiredFirstPartyProvider
        )
        let providerCompatibility: FirstPartyProviderCompatibility?
        switch handshake {
        case .accepted(let compatibility):
            providerCompatibility = compatibility
        case .providerIncompatible:
            return publish(.incompatible, token: token)
        case .failed:
            return publish(.handshakeFailed, token: token)
        }
        guard isCurrent(token) else { return .superseded }
        let candidate = MootCaller(
            transport: authenticated,
            serverName: DaemonContract.serverName,
            estateIdentity: .daemon(
                estate: descriptor.estateIdentifier,
                service: descriptor.serviceIdentifier
            ),
            firstPartyProviderCompatibility: providerCompatibility
        )
        guard await Self.pingSucceeds(candidate) else {
            return publish(.handshakeFailed, token: token)
        }
        // Advance the high-water only for a descriptor that passed EVERY gate,
        // including the authenticated handshake. Advancing earlier would let an
        // unauthenticated peer push the watermark forward with a descriptor it
        // never proved, and so lock out the genuine daemon behind it.
        if isCurrent(token) {
            lastCredentialGeneration = max(lastCredentialGeneration ?? 0, descriptor.credentialGeneration)
            lastDescriptorGeneration = max(lastDescriptorGeneration ?? 0, descriptor.descriptorGeneration)
            boundEstateIdentifier = boundEstateIdentifier ?? descriptor.estateIdentifier
            boundServiceIdentifier = boundServiceIdentifier ?? descriptor.serviceIdentifier
        }
        return publish(.ready(descriptor), token: token, caller: candidate)
    }

    /// Whether this attempt still owns the right to publish.
    private func isCurrent(_ token: UInt64) -> Bool { token == generation }

    /// Publish an outcome if this attempt is still current, otherwise discard it.
    ///
    /// The caller is replaced in the same step as the state so the two can never
    /// disagree: a published `.ready` always carries its caller, and every other
    /// published outcome clears it.
    private func publish(
        _ outcome: DaemonReadinessState,
        token: UInt64,
        caller newCaller: MootCaller? = nil
    ) -> DaemonReadinessState {
        guard isCurrent(token) else { return .superseded }
        state = outcome
        caller = newCaller
        return outcome
    }
}

#endif // os(macOS)
