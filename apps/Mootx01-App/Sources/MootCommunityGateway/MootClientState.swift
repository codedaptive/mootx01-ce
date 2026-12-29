// MootClientState is a projection of DaemonReadinessState, which is macOS-only.
// iOS is embedded-only (EstatePlatformCapability.embeddedOnly) and has no daemon
// connection to describe, so the whole file is guarded.
#if os(macOS)
import Foundation

// MARK: - Client state
//
// What a macOS surface may honestly say about its connection to the estate.
//
// The states below are a PROJECTION of two observations that already exist —
// the provider's registration status and `DaemonReadinessState` — into the
// vocabulary a view can render. `MootClientStateProjection` is a pure, total function so the
// mapping can be exhaustively tested without a daemon, a login item, or a port.
//
// TWO DISTINCTIONS ARE DELIBERATELY PRESERVED rather than collapsed, because
// collapsing them would destroy the only thing a user could act on:
//
//   - `updateDaemonRequired` vs `updateAppRequired`. Both are "a version does
//     not match", but one is fixed by updating the daemon and the other by
//     updating the app, and the client must never resolve the second by
//     stopping or downgrading the daemon. A single "update required" state
//     would leave the user guessing which.
//
//   - `authenticationFailed` vs `handshakeFailed`. The first means the session
//     never authenticated. The second means it authenticated and then the
//     daemon disagreed with its own descriptor — a much more serious condition,
//     since something authenticated is misreporting which estate it holds.
//
// `providerUnavailable` is likewise distinct from `notInstalled`: launchd being
// unable to find the bundle at all is a broken installation, not an
// un-run installation, and the remedies differ.
//
// NOTHING HERE IS DERIVED FROM A LISTENING PORT. Readiness already refuses that
// definition, and `MootClientStateProjection` inherits the refusal: no input it accepts can
// report `.ready` without a descriptor that passed every readiness gate.

/// What a surface may say about its connection to the estate.
public enum MootClientState: Sendable, Equatable {

    /// The user must approve the provider before anything else can proceed.
    case approvalRequired

    /// A registration request is in flight.
    case installing

    /// The provider has never been registered.
    case notInstalled

    /// launchd cannot find the provider bundle.
    case providerUnavailable

    /// Registered and approved; no descriptor has passed every gate yet.
    case starting

    /// Every readiness gate passed. Carries the estate that was agreed to.
    case ready(EstateIdentity)

    /// The daemon is older than this client supports; the DAEMON must update.
    case updateDaemonRequired(found: SemanticVersion, minimum: SemanticVersion)

    /// The daemon is newer than this client understands; the APP must update.
    /// The client never stops or downgrades the daemon to resolve this.
    case updateAppRequired(found: SemanticVersion, maximumExclusive: SemanticVersion)

    /// A descriptor was read but this client does not contract with it.
    case incompatible

    /// No authenticated session could be established.
    case authenticationFailed

    /// The session authenticated and the daemon then disagreed with its own
    /// descriptor, or its dispatcher did not answer.
    case handshakeFailed

    // MARK: - Takeover client states
    //
    // Client side of DECISION_INSTALL_TAKEOVER_2026-09-08 (accepted; R-109). No production
    // code path emits these cases: `MootClientStateProjection.state()` maps only
    // `DaemonReadinessState` observations, and no production code matches on them.
    // Their producer is open feature `takeover-client-states`.

    /// A newer bundled provider has been detected and is ready for the user to
    /// accept a takeover.
    ///
    /// No production code path produces this case.
    case takeoverAvailable

    /// A takeover is available but requires explicit user approval before
    /// proceeding (e.g., a schema upgrade or authority change is involved).
    ///
    /// No production code path produces this case.
    case takeoverApprovalRequired

    /// A takeover has been accepted and is currently in progress.
    ///
    /// No production code path produces this case.
    case takeoverInProgress
}

#endif // os(macOS)
