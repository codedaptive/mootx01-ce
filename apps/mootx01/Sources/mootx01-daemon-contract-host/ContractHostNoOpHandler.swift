import AriaMCP
import ServingLib

// MARK: - No-op community handler (pre-bind phase only)

/// Placeholder handler for the pre-bind HTTPServer.
///
/// The pre-bind server is never told to serve; it only calls bind() to reserve
/// the port. This handler is never dispatched to.
struct ContractHostNoOpHandler: CommunityToolHandler {
    func isCommunityTool(_ name: String) -> Bool { false }
    var communityToolList: [ProjectedTool] { [] }
    func dispatch(name: String, arguments: JSONValue, recallPolicy: FirstPartyRecallPolicy) async throws -> JSONValue {
        throw JSONRPCError(code: JSONRPCErrorCode.methodNotFound, message: "no tools")
    }
}
