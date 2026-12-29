// macOS-only, as the rest of the daemon contract: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no resident provider.
#if os(macOS)
import AriaMCPWire
import ServingLib
import Foundation

/// The verdict on one descriptor.
public enum DaemonCompatibility: Sendable, Equatable {

    /// Every structural gate passed. Necessary, never sufficient: the caller
    /// still has to authenticate and complete the MCP handshake.
    case compatible

    /// A structural field of the descriptor is wrong.
    case invalidDescriptor(DaemonDescriptorDefect)

    /// The descriptor is structurally sound but does not advertise every
    /// required capability. Sorted by wire spelling for a stable diagnostic.
    case missingCapabilities([DaemonCapability])

    /// The daemon is older than this client's supported range. The user is
    /// asked to update the DAEMON; the client does not route and does not fall
    /// back to an unauthenticated path.
    case updateDaemonRequired(found: SemanticVersion, minimum: SemanticVersion)

    /// The daemon is newer than this client understands. The user is asked to
    /// update the APP. The client never stops or downgrades the daemon — a
    /// newer daemon is presumed correct and this client presumed stale.
    case updateAppRequired(found: SemanticVersion, maximumExclusive: SemanticVersion)

    /// The descriptor is structurally sound but the companion `ProviderVersionVector`
    /// failed the 4-axis compatibility check. The associated verdict names which axis
    /// closed: `keepOwnerNoOverlap` (management mismatch), `updateApp` (data-plane
    /// mismatch), `generationDowngrade` (release generation is zero), or
    /// `candidateCannotReadEstate` (estate schema out of range — not checked at connect
    /// time; the takeover coordinator checks it).
    case vectorIncompatible(VersionCompatibilityVerdict)
}

#endif // os(macOS)
