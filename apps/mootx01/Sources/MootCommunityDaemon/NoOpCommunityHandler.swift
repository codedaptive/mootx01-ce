// NoOpCommunityHandler.swift
// The tool-less community handler of the pre-bind HTTPServer (macOS with Security only).

import AriaMCP
import ServingLib

#if canImport(Security)
/// A no-op community handler used only for the pre-bind HTTPServer.
///
/// This handler owns no tools and never serves a request. It exists purely
/// so ARIA_MCPDispatcher.init(info:communityHandler:) compiles without a
/// real tool set during the pre-bind phase (before activation).
struct NoOpCommunityHandler: CommunityToolHandler {
    func isCommunityTool(_ name: String) -> Bool { false }
    var communityToolList: [ProjectedTool] { [] }
    func dispatch(name: String, arguments: JSONValue, recallPolicy: FirstPartyRecallPolicy) async throws -> JSONValue {
        throw JSONRPCError(code: JSONRPCErrorCode.methodNotFound, message: "no tools")
    }
}
#endif
