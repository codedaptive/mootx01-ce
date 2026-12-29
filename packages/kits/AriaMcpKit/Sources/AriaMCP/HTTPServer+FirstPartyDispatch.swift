// HTTPServer+FirstPartyDispatch.swift
//
// One function, `firstPartyDispatch`, over 150 lines: its body is one ordered
// chain of authenticate, parse and per-method branches that all seal through
// the same authenticated request, so it cannot be split without a logic edit.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LoopbackHTTP
import ServingLib

extension HTTPServer {
    /// The authenticated request lane.
    ///
    /// The middleware runs to completion before `JSONValue.parse` is reached —
    /// an unauthenticated peer never reaches the JSON parser, let alone the
    /// dispatcher. Every response leaving here is MACed, including the empty 204
    /// a notification receives and any error emitted after authenticated
    /// dispatch.
    static func firstPartyDispatch(
        _ request: StrictHTTPRequest,
        dispatcher: ARIA_MCPDispatcher,
        auth: FirstPartyAuthServer,
        applicationService: (any FirstPartyApplicationService)? = nil,
        estateHosts: [EstateHostStatus] = [],
        estateKit: GeniusLocusKit? = nil,
        managerSetupWindowOpener: (any ManagerSetupWindowOpener)? = nil
    ) async -> HTTPResponse {
        let authenticated: FirstPartyAuthenticatedRequest
        do {
            authenticated = try await auth.authenticate(request)
        } catch let error as FirstPartyAuthError {
            // A replay is a conflict rather than a credential failure, and a
            // wrong media type is neither; everything else is 401. No branch
            // carries any detail beyond a short code.
            switch error {
            case .replayedSequence, .sequenceExhausted:
                return firstPartyError(status: 409, code: "conflict")
            case .malformedRequest:
                return firstPartyError(status: 415, code: "unsupported_media_type")
            default:
                return firstPartyError(status: 401, code: "unauthorized")
            }
        } catch {
            return firstPartyError(status: 401, code: "unauthorized")
        }

        // Authenticated. The identity reported by `initialize` on this lane is
        // taken from the authenticator that just verified the request — never
        // from the dispatcher the caller supplied — so the advertised capability
        // and the enforced authentication cannot disagree.
        let identified = dispatcher.withVerifiedFirstPartyRequest(
            authenticated,
            identity: await auth.identity
        )

        // Only now is the body parsed.
        let parsed: JSONValue
        do {
            parsed = try JSONValue.parse(authenticated.body)
        } catch {
            return await sealed(
                auth: auth, authenticated: authenticated,
                response: jsonRPCErrorHTTPResponse(.null, code: JSONRPCErrorCode.parseError, message: "Parse error")
            )
        }
        guard let rpc = JSONRPCRequest.decode(parsed) else {
            return await sealed(
                auth: auth, authenticated: authenticated,
                response: jsonRPCErrorHTTPResponse(
                    .null, code: JSONRPCErrorCode.invalidRequest,
                    message: "Invalid Request: malformed JSON-RPC envelope"
                )
            )
        }
        // The session restriction. A notification (no `id` member), with or
        // without params, on a restricted or unrestricted session, gets the
        // sealed empty 204 and leaves the session as it was; an explicit null id
        // is an id, not a notification.
        if rpc.method == ServingProfile.mootx01.restrictRecallToExportableMethod {
            if rpc.isNotification {
                return await sealed(
                    auth: auth, authenticated: authenticated, response: HTTPResponse(status: 204)
                )
            }
            guard rpc.params == nil,
                  let id = rpc.id,
                  await auth.restrictRecallToExportable(authenticated: authenticated) else {
                return await sealed(
                    auth: auth,
                    authenticated: authenticated,
                    response: jsonRPCErrorHTTPResponse(
                        rpc.id ?? .null,
                        code: JSONRPCErrorCode.invalidParams,
                        message: "Invalid session restriction request"
                    )
                )
            }
            return await sealed(
                auth: auth,
                authenticated: authenticated,
                response: jsonRPCHTTPResponse(JSONRPCResponse.ok(
                    id,
                    .object(["restricted": .bool(true)])
                ), logger: Logging.stderr)
            )
        }
        // The hosted-estates listing: the body GET /api/admin/estates serves, held
        // to the same verified session. A restricted session is not served it; it
        // falls through to the dispatcher below, which answers any unknown name
        // with method-not-found (a restricted notification gets the generic 204).
        // An unrestricted notification (no `id` member), with or without params,
        // gets the same sealed empty 204.
        // On an unrestricted session, a call with an `id` and params is
        // invalid-params, never a listing; an explicit null id is an id, not a
        // notification.
        if rpc.method == ServingProfile.mootx01.hostedEstatesMethod,
           !authenticated.restrictsRecallToExportable {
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
                        message: "Invalid hosted estates request"
                    )
                )
            }
            // With no estate source the reply is an error, never a partial listing.
            guard let listing = await hostedEstatesResult(
                dispatcher: dispatcher, estateHosts: estateHosts, estateKit: estateKit
            ) else {
                return await sealed(
                    auth: auth,
                    authenticated: authenticated,
                    response: jsonRPCErrorHTTPResponse(
                        id,
                        code: JSONRPCErrorCode.internalError,
                        message: "Hosted estates unavailable"
                    )
                )
            }
            return await sealed(
                auth: auth,
                authenticated: authenticated,
                response: jsonRPCHTTPResponse(JSONRPCResponse.ok(id, listing), logger: Logging.stderr)
            )
        }
        // The manager setup window. A restricted session skips it and falls through
        // to the dispatcher, as with hosted-estates: method-not-found for a call with
        // an `id`, the generic 204 for a notification. A serve with
        // no opener falls to the application service, then to the dispatcher (a call
        // with an `id` the service does not answer gets method-not-found; such a
        // notification gets the generic 204).
        if rpc.method == ServingProfile.mootx01.openManagerSetupWindowMethod,
           !authenticated.restrictsRecallToExportable,
           let managerSetupWindowOpener {
            return await managerSetupWindowResponse(
                rpc, auth: auth, authenticated: authenticated, opener: managerSetupWindowOpener
            )
        }
        // Restricted LAN sessions never reach application sync operations.
        // Sync is absent from tools/list and from the unauthenticated dispatcher.
        if !authenticated.restrictsRecallToExportable,
           let response = await applicationService?.handle(rpc) {
            return await sealed(auth: auth, authenticated: authenticated, response: jsonRPCHTTPResponse(response, logger: Logging.stderr))
        }
        guard let response = await holdingForegroundGate(
            estateKit?.foregroundGate, method: rpc.method, params: rpc.params, now: { Date() }, { await identified.handle(rpc) }
        ) else {
            return await sealed(
                auth: auth, authenticated: authenticated, response: HTTPResponse(status: 204)
            )
        }
        return await sealed(auth: auth, authenticated: authenticated, response: jsonRPCHTTPResponse(response, logger: Logging.stderr))
    }
}
