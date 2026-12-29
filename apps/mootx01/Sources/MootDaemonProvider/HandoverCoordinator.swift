import Foundation
import AriaMCP

// MARK: - The two-phase handover state machine
//
// Eight steps, in order, no skipping, no repetition, no reordering. Every
// step method FIRST judges the machine's position and only then invokes its
// injected authority — so a sequencing violation refuses BEFORE the side
// effect, and the tests can prove "no callback occurs out of order" by
// counting authority invocations across every illegal call.
//
// The coordinator owns SEQUENCE, not substance: the estate, installer, and
// process authorities are injected, the lease comes from
// `LeaseAuthority`, and target-side activation is a caller-supplied closure
// so the coordinator never constructs a provider itself.

/// The two-phase handover coordinator.
public actor HandoverCoordinator {

    private let estate: any EstateLifecycleAuthority
    let installer: any InstallerAuthority
    let process: any ProcessExitAuthority
    private let sourceAuthentication: any SourceAuthenticationAuthority

    /// The machine's position. Exposed for tests and the arbiter observation.
    public internal(set) var step: HandoverStep = .idle

    /// The source identity captured at step 2, bound into the lease.
    private var authenticatedSource: SigningIdentityDescriptor?

    public init(
        estate: any EstateLifecycleAuthority,
        installer: any InstallerAuthority,
        process: any ProcessExitAuthority,
        sourceAuthentication: any SourceAuthenticationAuthority
    ) {
        self.estate = estate
        self.installer = installer
        self.process = process
        self.sourceAuthentication = sourceAuthentication
    }

    /// The step the machine will accept next — what a sequencing violation
    /// reports as `expected`. Terminal states accept nothing and report
    /// themselves.
    var nextLegalStep: HandoverStep {
        switch step {
        case .idle: return .targetPrepared
        case .targetPrepared: return .sourceAuthenticated
        case .sourceAuthenticated: return .estateClosed
        case .estateClosed: return .leaseIssued
        case .leaseIssued: return .sourceExited
        case .sourceExited: return .targetReady
        case .targetReady: return .sourceRemoved
        case .sourceRemoved, .rolledBack, .recoveryRequired: return step
        }
    }

    /// Refuse unless `requested` is exactly the next legal step. Runs BEFORE
    /// the step's authority is invoked, always.
    func gate(_ requested: HandoverStep) throws {
        guard nextLegalStep == requested, step != requested else {
            throw DaemonProviderError.handoverSequenceViolation(
                expected: nextLegalStep, requested: requested
            )
        }
    }

    /// Step 1 — install the target, disabled.
    public func prepareTarget() async throws {
        try gate(.targetPrepared)
        try await installer.prepareTargetDisabled()
        step = .targetPrepared
    }

    /// Step 2 — authenticate the source; capture its signing identity.
    public func authenticateSource() async throws -> SigningIdentityDescriptor {
        try gate(.sourceAuthenticated)
        let identity = try await sourceAuthentication.authenticateSource()
        authenticatedSource = identity
        step = .sourceAuthenticated
        return identity
    }

    /// Step 3 — quiesce the source in the mandated order (stop writes, drain,
    /// checkpoint, close) and durably increment the provider generation via
    /// the caller-supplied generation advance.
    ///
    /// - Parameter advanceGenerations: Performs the durable increment under
    ///   the source's lock; returns the post-increment record the lease will
    ///   carry.
    public func quiesceSource(
        advanceGenerations: @Sendable () throws -> ProviderGenerations
    ) async throws -> ProviderGenerations {
        try gate(.estateClosed)
        // The order is the contract: writes stop before draining, the drain
        // completes before the checkpoint, the checkpoint lands before the
        // close. Reordering any pair loses acknowledged work.
        try await estate.stopWrites()
        try await estate.drain()
        try await estate.checkpoint()
        try await estate.closeEstate()
        let generations = try advanceGenerations()
        step = .estateClosed
        return generations
    }

    /// Step 4 — issue the MACed, expiring, single-use lease, bound to the
    /// authenticated source identity captured at step 2.
    public func issueLease(
        authority: LeaseAuthority,
        estate estateProof: EstateReadyProof,
        sourceInstance: UUID, targetInstance: UUID,
        targetIdentity: SigningIdentityDescriptor,
        generations: ProviderGenerations,
        installationRoot: [UInt8]
    ) async throws -> HandoverLease {
        try gate(.leaseIssued)
        guard let source = authenticatedSource else {
            // Unreachable through the gate (step 2 sets it), but a lease
            // without a source identity must never exist.
            throw DaemonProviderError.handoverSequenceViolation(
                expected: .sourceAuthenticated, requested: .leaseIssued
            )
        }
        let lease = authority.issue(
            estate: estateProof,
            sourceInstance: sourceInstance, targetInstance: targetInstance,
            sourceIdentity: source, targetIdentity: targetIdentity,
            generations: generations,
            installationRoot: installationRoot
        )
        step = .leaseIssued
        return lease
    }
}
