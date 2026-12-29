// macOS-only, as the rest of the daemon contract: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no resident provider.
#if os(macOS)

// MARK: - Capabilities

/// What a resident daemon says it can do.
///
/// Raw values are the stable wire spelling — the daemon publishes these
/// strings, so they are hyphenated rather than camel-cased and must not change
/// without a `DaemonContract.schemaVersion` bump.
public enum DaemonCapability: String, CaseIterable, Sendable, Codable, Comparable {

    /// The daemon authenticates first-party clients and refuses unauthenticated
    /// callers. Required: without it a client cannot prove who it is, and the
    /// daemon cannot prove it would care.
    case authenticatedFirstParty = "authenticated-first-party"

    /// The daemon serves the ARIA `moot_*` tool surface over MCP.
    case toolSurface = "tool-surface"

    /// The daemon owns a resident estate and is the single writer for it.
    case residentEstate = "resident-estate"

    /// The Enterprise daemon owns the continuous federation sync lifecycle.
    /// Community clients do not require or invoke it, but must be able to
    /// authenticate a descriptor that truthfully advertises it.
    case federationSync = "federation-sync"

    /// The resident daemon owns the private ProductDock attachment surface.
    /// This remains optional for Community clients and is never exposed on the
    /// public or LAN MCP lanes.
    case productDock = "product-dock"

    /// Ordered by wire spelling so any diagnostic listing capabilities — most
    /// visibly `DaemonCompatibility.missingCapabilities` — is deterministic
    /// rather than dependent on `Set` iteration order.
    public static func < (lhs: DaemonCapability, rhs: DaemonCapability) -> Bool {
        lhs.rawValue < rhs.rawValue
    }
}

#endif // os(macOS)
