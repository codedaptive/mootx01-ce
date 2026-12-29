// HTTPServer+ManagerSetupWindow.swift

import AriaMCPWire
import LoopbackHTTP
import ServingLib

extension HTTPServer {
    /// The sealed answer to `openManagerSetupWindowMethod` on a verified,
    /// unrestricted session: `{"setup_code": <code>}`, or invalidParams when a
    /// call carries params. A request with no `id` member is a notification: it
    /// gets the sealed empty 204 and the opener is not called. An explicit null
    /// id is an id. Any error the opener throws becomes one
    /// fixed internal-error message, so neither the error nor anything it carries
    /// (the code included) is logged or echoed.
    static func managerSetupWindowResponse(
        _ rpc: JSONRPCRequest,
        auth: FirstPartyAuthServer,
        authenticated: FirstPartyAuthenticatedRequest,
        opener: any ManagerSetupWindowOpener
    ) async -> HTTPResponse {
        if rpc.isNotification {
            return await sealed(
                auth: auth, authenticated: authenticated, response: HTTPResponse(status: 204)
            )
        }
        guard rpc.params == nil, let id = rpc.id else {
            return await sealed(
                auth: auth,
                authenticated: authenticated,
                response: jsonRPCErrorHTTPResponse(
                    rpc.id ?? .null,
                    code: JSONRPCErrorCode.invalidParams,
                    message: "Invalid manager setup window request"
                )
            )
        }
        let response: HTTPResponse
        do {
            let code = try await opener.openManagerSetupWindow()
            response = jsonRPCHTTPResponse(
                JSONRPCResponse.ok(id, .object(["setup_code": .string(code.value)])), logger: Logging.stderr
            )
        } catch {
            response = jsonRPCErrorHTTPResponse(
                id, code: JSONRPCErrorCode.internalError, message: "Manager setup window unavailable"
            )
        }
        return await sealed(auth: auth, authenticated: authenticated, response: response)
    }
}
