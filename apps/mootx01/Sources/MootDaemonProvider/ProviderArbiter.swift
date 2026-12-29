// One function of 142 lines (149 with its doc comment) under the arbiter's design header, kept whole under the small-files conversion's no-logic-change rule.

import Foundation

// MARK: - The provider arbiter
//
// One pure, deterministic function from an observation of the machine to one
// of the twelve states. Pure on purpose: an arbiter that reads the world
// while judging it can be raced; this one judges a snapshot the caller
// assembled, so two arbiters given the same observation MUST agree — which is
// what the golden winner-matrix tests pin.
//
// The winner rule, verbatim from the gate: an already running, authenticated,
// compatible provider wins REGARDLESS of whether it came from the direct
// installer or an app bundle. Installation source is not a priority rule. An
// incompatible newer daemon is left running and the app requires an update.
// An older daemon may be replaced only through explicit approved handover.
// Port liveness never elects a winner.

/// The deterministic arbiter.
public enum ProviderArbiter {

    /// Judge one observation.
    ///
    /// Precedence, highest first: recovery, explicit handover phases,
    /// conflicts, the winner rule over the single live authenticated lock
    /// owner, registration states, absence. Port observation NEVER changes
    /// the elected winner; it can only surface a `conflicted` squatter report
    /// when nothing legitimate is running.
    public static func arbitrate(_ observation: ArbiterObservation) -> ProviderArbiterState {
        // 1. Handover phases dominate everything: while the machine is mid-
        //    handover, no other reading of the world is actionable.
        switch observation.handover {
        case .targetFailedAfterSourceStopped: return .recoveryRequired
        case .preparing: return .handoverPreparing
        case .leaseIssued: return .handoverLeaseIssued
        case .sourceExitedLockReleased: return .handoverStarting
        case .none: break
        }

        // 2. Lock-claim pathologies.
        if observation.lockClaims.count >= 2 {
            return .conflicted(.multipleLockClaims)
        }

        if let claim = observation.lockClaims.first {
            // A claim whose process is gone is an indeterminate shutdown —
            // the lock says "held", the process table says "nobody".
            guard claim.liveness == .live else {
                return .conflicted(.indeterminateShutdown)
            }
            // Ownership must be PROVED. Port liveness is not proof; the
            // descriptor MAC + handshake is.
            guard claim.authentication == .authenticated else {
                return .conflicted(.unprovenOwnership)
            }
            switch observation.descriptor {
            case .present(let instance, let authentication):
                // Ready requires an AUTHENTICATED descriptor that AGREES
                // with the lock owner; anything else is a disagreement.
                guard instance == claim.instance, authentication == .authenticated else {
                    return .conflicted(.descriptorLockDisagreement)
                }
                // An authenticated but contract-incompatible provider is
                // surfaced as incompatible in BOTH directions: a newer
                // daemon is left running (the app updates), an older one is
                // replaced only through the explicit approved handover.
                guard claim.compatibility == .compatible else {
                    return .incompatible(claim.compatibility)
                }
                // THE WINNER RULE: the running authenticated compatible
                // lock owner wins, regardless of install source, version,
                // registration mechanism, or who holds the port.
                if observation.directRegistration == .registered
                    && observation.bundledRegistration == .registered {
                    return .duplicateRegistration(winner: claim.kind, instance: claim.instance)
                }
                return .ready(
                    providerKind: claim.kind, instance: claim.instance,
                    estate: claim.estate, version: claim.version
                )
            case .absent:
                // A live authenticated owner that has not published yet.
                guard claim.compatibility == .compatible else {
                    return .incompatible(claim.compatibility)
                }
                if observation.directRegistration == .registered
                    && observation.bundledRegistration == .registered {
                    return .duplicateRegistration(winner: claim.kind, instance: claim.instance)
                }
                // The registered-but-not-proven-ready states are used only
                // when the OWNER'S OWN mechanism actually shows a
                // registration — those states assert registration evidence,
                // and asserting it from zero evidence would be a lie. An
                // owner running outside every registration mechanism is a
                // launch-state disagreement and surfaces as conflicted
                // (`conflicted` includes launch disagreement; none of
                // the other eleven states is truthful here).
                switch claim.kind {
                case .direct where observation.directRegistration == .registered:
                    return .standaloneRegistered
                case .bundled where observation.bundledRegistration == .registered:
                    return .bundledRegistered
                default:
                    return .conflicted(.unregisteredLockOwner)
                }
            }
        }

        // 3. No lock claim at all. A published descriptor with no owner can
        //    never authenticate a replacement — report it, never trust it.
        if case .present = observation.descriptor {
            return .conflicted(.descriptorWithoutOwner)
        }
        // A port holder nothing can authenticate, with no legitimate state
        // to hide behind, is reported as the squatter it is.
        if observation.port == .unverifiedHolder {
            return .conflicted(.unverifiedPortHolder)
        }
        // Both mechanisms registered with nothing live and no owner:
        // ownership cannot be proved ("becomes a hard stop if ...
        // ownership cannot be proved") — UNLESS authority level 4 resolves it.
        if observation.directRegistration == .registered
            && observation.bundledRegistration == .registered {
            // Authority level 4: a MAC-verified preference may resolve the
            // dual-registration conflict when ALL six repair conditions are
            // explicitly met by the caller.  This covers the app-removal
            // scenario: the bundled artifact is gone, the direct provider is
            // schema-compatible, the census is unambiguous, and the preference
            // generation has not rolled back.
            //
            // A preference can request convergence but NEVER elects over a
            // live owner, a lease, a recovery state, a compatibility failure,
            // or an ambiguous census.  All six conditions must be true — any
            // false default keeps the conflict state (fail-closed).
            //
            // The six repair conditions include `bundledArtifactAbsentOrUnusable`
            // which, when true, confirms the BUNDLED artifact is absent/unusable.
            // This set of conditions authorises ONLY the direct-provider
            // (app-removal) outcome: the bundled provider's own artifact is proven
            // absent, so a preference for `.bundled` cannot be honoured and falls
            // through to `.conflicted` (fail-closed).  A preference for `.direct`
            // is the only path the repair gate resolves — no new wire state.
            if case .verified(let kind, _) = observation.preference,
               observation.noAuthenticatedLockOwner,
               observation.noHandoverInProgress,
               observation.bundledArtifactAbsentOrUnusable,
               observation.unambiguousCensus,
               observation.directProviderSchemaCompatible,
               observation.generationRollbackChecksPassed {
                switch kind {
                case .direct: return .standaloneRegistered
                // bundled preference cannot be honoured: `bundledArtifactAbsentOrUnusable`
                // proves the bundled executable is absent — electing it would produce an
                // immediate launch failure.  Fall through to conflicted (fail-closed).
                case .bundled: break
                }
            }
            return .conflicted(.dualRegistrationUnproven)
        }
        if observation.bundledRegistration == .awaitingApproval {
            return .bundledAwaitingApproval
        }
        if observation.directRegistration == .registered {
            return .standaloneRegistered
        }
        if observation.bundledRegistration == .registered {
            return .bundledRegistered
        }
        return .absent
    }
}
