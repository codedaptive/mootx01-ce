// CommunityContractDispatch+ToolList.swift
// The CommunityToolHandler tool-name test and the tools/list entries.

import AriaMCP
import Foundation

extension CommunityContractDispatch {
    // MARK: CommunityToolHandler

    /// True for any tool name prefixed with `moot_community_`.
    ///
    /// This prefix is owned by the community-contract tool namespace.
    /// No other tool names in the ARIA_MCP surface use this prefix.
    public func isCommunityTool(_ name: String) -> Bool {
        name.hasPrefix("moot_community_")
    }

    /// The `ProjectedTool` entries for the tools/list response.
    ///
    /// Families: identity (1), estate lifecycle (6), capture (2), review (6), and,
    /// when their coordinators are present, obsidian (6), transfer (9) and LAN (5).
    ///
    /// The obsidian, transfer, and LAN tool families are gated on their coordinator
    /// being injected at daemon init (gating pattern). When a coordinator
    /// is nil, the tools are absent from the list and any dispatch call to them
    /// returns a `failed{daemon-blocked}` fallback. Tool counts by variant:
    ///   base (identity+estate+capture+review) → 15 total
    ///   + obsidian only  → 21 total
    ///   + transfer only  → 24 total (base + 9)
    ///   + lan only       → 20 total (base + 5)
    ///   + all three      → 35 total
    public var communityToolList: [ProjectedTool] {
        [identityTool] + estateTools + captureTools + reviewTools
            + (obsidian != nil ? obsidianTools : [])
            + (transfer != nil ? transferTools : [])
            + (lan != nil ? lanTools : [])
    }
}
