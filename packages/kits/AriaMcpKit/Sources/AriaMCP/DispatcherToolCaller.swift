import AriaMCPWire
import ServingLib

struct DispatcherToolCaller: MCPToolCaller {
    let dispatcher: ARIA_MCPDispatcher

    func callTool(name: String, arguments: JSONValue, params: [String: JSONValue]) async throws -> JSONValue {
        if let schemaVersion = params["schema_version"]?.stringValue {
            guard Self.isSchemaVersionAccepted(schemaVersion) else {
                throw JSONRPCError(
                    code: JSONRPCErrorCode.invalidParams,
                    message: "schema_version '\(schemaVersion)' not accepted by this server"
                )
            }
        }
        if dispatcher.firstPartyIdentity != nil {
            guard let verifiedContext = dispatcher.firstPartyProviderCallContext else {
                throw JSONRPCError(
                    code: JSONRPCErrorCode.methodNotFound,
                    message: "Method not found: \(name)"
                )
            }

            if let communityHandler = dispatcher.communityHandler, communityHandler.isCommunityTool(name) {
                let authorityPolicy = await dispatcher.communityRecallPolicyAuthority
                    .currentFirstPartyRecallPolicy(for: verifiedContext)
                return try await communityHandler.dispatch(
                    name: name, arguments: arguments,
                    recallPolicy: verifiedContext.narrowedRecallPolicy(by: authorityPolicy))
            }

            if let firstPartyProvider = dispatcher.firstPartyProvider,
               await firstPartyProvider.isFirstPartyProviderTool(name) {
                return try await FirstPartyProviderAdmission.dispatch(
                    name: name,
                    arguments: arguments,
                    compatibility: params["first_party_provider"],
                    verifiedContext: verifiedContext,
                    provider: firstPartyProvider,
                    recallPolicyAuthority: dispatcher.firstPartyRecallPolicyAuthority
                )
            }

            throw JSONRPCError(
                code: JSONRPCErrorCode.methodNotFound,
                message: "Method not found: \(name)"
            )
        }
        guard let tooling = dispatcher.tooling else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.methodNotFound,
                message: "Method not found: \(name)"
            )
        }
        return try await tooling.dispatch(name: name, arguments: arguments)
    }

    private static func isSchemaVersionAccepted(_ version: String) -> Bool {
        let parts = version.split(separator: ".", maxSplits: 2, omittingEmptySubsequences: false)
        guard parts.count == 3, parts[0] == "geniuslocus" else { return false }
        return true
    }
}
