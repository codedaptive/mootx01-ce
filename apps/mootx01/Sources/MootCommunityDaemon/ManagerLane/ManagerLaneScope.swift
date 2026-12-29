// ManagerLaneScope.swift
//
// What the manager lane serves: the calls moot-mgr makes and nothing else.

import AriaMCP
import ServingLib

public enum ManagerLaneScope {
    /// Community tools the lane never serves.
    public static let excludedCommunityTools: Set<String> = ["moot_community_capture_choices", "moot_community_capture"]
    /// Provider tools the lane serves.
    public static let providerTools: Set<String> = [
        "moot_memory_search", "moot_lens_contradiction", "moot_fact_search",
        "moot_review_tunnel", "moot_review_fact", "moot_connection_proposals",
    ]
    /// The authenticated GET routes.
    public static let getPaths: Set<String> = ["/api/lattice", "/api/admin/estates"]

    public static func admits(_ request: JSONRPCRequest, isCommunityTool: (String) -> Bool) -> Bool {
        switch request.method {
        case "ping", ServingProfile.mootx01.hostedEstatesMethod:
            return true
        case "tools/call":
            guard let name = request.params?.objectValue?["name"]?.stringValue else { return false }
            return providerTools.contains(name) || (isCommunityTool(name) && !excludedCommunityTools.contains(name))
        default:
            return false
        }
    }
}
