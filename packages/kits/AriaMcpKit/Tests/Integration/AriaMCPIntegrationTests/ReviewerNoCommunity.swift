// The first-party reviewer fixture's community handler: it owns no tools and refuses every call.

import ServingLib
@testable import AriaMCP

struct ReviewerNoCommunity: CommunityToolHandler {
    func isCommunityTool(_ name: String) -> Bool { false }
    var communityToolList: [ProjectedTool] { [] }
    func dispatch(name: String, arguments: JSONValue, recallPolicy: FirstPartyRecallPolicy) async throws -> JSONValue {
        throw JSONRPCError(code: JSONRPCErrorCode.methodNotFound, message: name)
    }
}
