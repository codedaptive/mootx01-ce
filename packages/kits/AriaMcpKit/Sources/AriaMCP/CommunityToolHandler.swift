// CommunityToolHandler.swift
import AriaMCPWire
import ServingLib

/// A community-contract tool handler that MootCommunityDaemon injects into
/// ARIA_MCPDispatcher without creating a circular dependency.
///
/// Defined here (in AriaMCP) so conformers in MootCommunityDaemon can import
/// AriaMCP and satisfy the protocol — the dependency direction is correct.
/// MootDaemonProvider is frozen; this protocol lives in AriaMCP, which
/// MootCommunityDaemon already imports.
///
/// Community tools use the `moot_community_` name prefix. The dispatcher calls
/// `isCommunityTool(_:)` before falling through to the `ToolDispatcher`, so
/// community tools are served without a GeniusLocusKit actor.
public protocol CommunityToolHandler: Sendable {
    /// True when `name` is a community tool this handler owns.
    func isCommunityTool(_ name: String) -> Bool
    /// The ProjectedTool entries for tools/list.
    var communityToolList: [ProjectedTool] { get }
    /// Dispatch one community tool call. Throws JSONRPCError on failure.
    ///
    /// `recallPolicy` is the caller's real unlock for this call (LOCUSKIT_SPEC
    /// § B-8c): the verified first-party context's
    /// policy restricted by the daemon's Community grant authority (by default
    /// the live sensitivity unlock grant; stable-provider calls use their own
    /// no-grant authority and are not lifted by it). It is never read from the
    /// request arguments. A handler that reads or tombstones records keeps to
    /// it; the community review hides records above it and skips them.
    func dispatch(name: String, arguments: JSONValue, recallPolicy: FirstPartyRecallPolicy) async throws -> JSONValue
}
