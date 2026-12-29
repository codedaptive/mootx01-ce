// MootClientStateProjection projects DaemonReadinessState, which is macOS-only.
// iOS is embedded-only (EstatePlatformCapability.embeddedOnly) and has no daemon
// connection to describe, so the whole file is guarded.
#if os(macOS)

/// Projects registration and readiness observations into a client state.
public enum MootClientStateProjection {

    /// The state a surface should show.
    ///
    /// Order matters and is load-bearing. Approval is checked first because it
    /// is the one condition only the user can clear, and reporting anything
    /// else while it is outstanding would send them somewhere useless. A broken
    /// bundle is checked next because no amount of waiting fixes it.
    ///
    /// - Parameters:
    ///   - registration: The provider's registration status.
    ///   - registrationInFlight: Whether a registration request is running.
    ///     Known by the caller that issued it; not observable from status.
    ///   - readiness: The last readiness outcome, or nil if none has completed.
    /// - Returns: The state to render.
    public static func state(
        registration: ProviderRegistrationObservation,
        registrationInFlight: Bool,
        readiness: DaemonReadinessState?
    ) -> MootClientState {
        switch registration {
        case .requiresApproval:
            return .approvalRequired
        case .notFound:
            return .providerUnavailable
        case .notRegistered:
            return registrationInFlight ? .installing : .notInstalled
        case .enabled:
            break
        }

        guard let readiness else { return .starting }

        switch readiness {
        case .ready(let descriptor):
            return .ready(
                .daemon(
                    estate: descriptor.estateIdentifier,
                    service: descriptor.serviceIdentifier
                )
            )
        case .unavailable:
            // Approved and running, but nothing has published a descriptor yet.
            // That is the normal shape of a daemon still coming up.
            return .starting
        case .superseded:
            // A newer attempt is already running; this one's outcome is not the
            // surface's answer.
            return .starting
        case .incompatible:
            return .incompatible
        case .authenticationFailed:
            return .authenticationFailed
        case .handshakeFailed:
            return .handshakeFailed
        case .updateDaemonRequired(let found, let minimum):
            return .updateDaemonRequired(found: found, minimum: minimum)
        case .updateAppRequired(let found, let maximumExclusive):
            return .updateAppRequired(found: found, maximumExclusive: maximumExclusive)
        }
    }
}

#endif // os(macOS)
