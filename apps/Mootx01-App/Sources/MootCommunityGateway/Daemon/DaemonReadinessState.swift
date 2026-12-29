// macOS-only, as DaemonReadiness is: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no resident provider.
#if os(macOS)

/// Where a readiness attempt ended.
public enum DaemonReadinessState: Sendable, Equatable {

    /// No descriptor could be read.
    case unavailable

    /// A descriptor was read but this client does not contract with it. Failed
    /// at gate 1; no authentication was attempted.
    case incompatible

    /// The descriptor was compatible but no authenticated session was
    /// established. Failed at gate 2.
    case authenticationFailed

    /// The session authenticated but the daemon's MCP handshake disagreed with
    /// its own descriptor — including a mismatched instance or estate
    /// identifier — or the dispatcher did not answer a ping.
    case handshakeFailed

    /// The daemon is older than this client supports. The user must update the
    /// DAEMON. Distinct from `.incompatible` because it is actionable: the
    /// client knows exactly what is wrong and what would fix it.
    case updateDaemonRequired(found: SemanticVersion, minimum: SemanticVersion)

    /// The daemon is newer than this client understands. The user must update
    /// the APP. The client never stops or downgrades the daemon.
    case updateAppRequired(found: SemanticVersion, maximumExclusive: SemanticVersion)

    /// Every gate passed. Carries the matched descriptor.
    case ready(DaemonDescriptor)

    /// The attempt was superseded by a newer `connect()` before it could
    /// publish. Reported to the caller that ran it, never stored.
    case superseded
}

#endif // os(macOS)
