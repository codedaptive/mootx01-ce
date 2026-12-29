// ARIA_MCPDispatcher+Handle.swift
import AriaMCPWire
import OSLog
import ServingLib

extension ARIA_MCPDispatcher {
    /// Handle one parsed inbound request. Returns the response or `nil`
    /// if the request is a notification (in which case the server must
    /// stay silent on the wire per JSON-RPC 2.0).
    public func handle(_ request: JSONRPCRequest) async -> JSONRPCResponse? {
        // For notifications, we run the side-effect (none today) and
        // swallow any reply. The JSON-RPC spec is explicit: a server
        // MUST NOT reply to a notification.
        if request.isNotification {
            await handleNotification(request)
            return nil
        }
        // From here on, every request must produce a response. If the
        // id is missing despite the request not being a notification,
        // the request was malformed — answer with invalidRequest using
        // a null id, as the spec instructs.
        let id = request.id ?? .null
        do {
            let result = try await route(request)
            return .ok(id, result)
        } catch let error as JSONRPCError {
            return .failure(id, error)
        } catch {
            return .failure(
                id,
                JSONRPCError(
                    code: JSONRPCErrorCode.internalError,
                    message: "Internal error: \(error)"
                )
            )
        }
    }

    /// Route one already-validated request to the method handler. The
    /// caller has confirmed `request.id` is present, so this method
    /// only needs to know about the method name and params.
    private func route(_ request: JSONRPCRequest) async throws -> JSONValue {
        try await holdingForegroundGate(foregroundGate, method: request.method, params: request.params, now: { Date() }) {
            try checkCredentials(request: request)
            switch request.method {
            case "initialize":
                return mcpInitializeResult(
                    params: request.params, serverName: info.name, serverVersion: info.version,
                    fields: FirstPartyInitializeFields(identity: firstPartyIdentity, provider: firstPartyProvider)
                )
            case "ping":
                return .object([:])
            case "tools/list":
                return await mcpToolsListResult(source: DispatcherToolListSource(dispatcher: self))
            case "tools/call":
                return try await mcpToolsCallResult(params: request.params, caller: DispatcherToolCaller(dispatcher: self))
            case "resources/list":
                return .object(["resources": .array([])])
            case "prompts/list":
                return .object(["prompts": .array([])])
            default:
                throw JSONRPCError(
                    code: JSONRPCErrorCode.methodNotFound,
                    message: "Method not found: \(request.method)"
                )
            }
        }
    }

    /// Notifications carry one-way information from the client
    /// (initialized, cancellations). The server logs every notification
    /// to stderr and sends no JSON-RPC reply — per spec, notifications
    /// never receive a response.
    private func handleNotification(_ request: JSONRPCRequest) async {
        Logging.stderr.log("notification: \(request.method)")
    }

    // MARK: - Credential seam

    /// Local-owner credential check (ARIA_MCP_SPEC §6.7). Allow-all in v1.0:
    /// the connection is a process the machine owner launched; no credential
    /// is needed. The seam is the chokepoint — v1.1 drops in token or OAuth
    /// validation here without changing the call site in route().
    private func checkCredentials(request: JSONRPCRequest) throws {
        // v1.0: allow all. v1.1 expansion point.
    }
}
