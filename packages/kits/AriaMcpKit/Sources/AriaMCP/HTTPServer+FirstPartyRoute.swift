// HTTPServer+FirstPartyRoute.swift

import Foundation
import GeniusLocusKit
import LoopbackHTTP
import ServingLib

extension HTTPServer {
    // MARK: - First-party authenticated lane
    //
    // The first-party lane's routing, in this file and its sibling
    // `HTTPServer+FirstParty*.swift` files, is reachable only when a
    // `FirstPartyAuthServer` was supplied. With none, `serve` never consults
    // `isFirstPartyTarget` and the whole subtree falls through to `route()`, which
    // 404s it (see the guard there).

    /// Collapse a strictly-parsed request into the `HTTPRequest` shape the
    /// third-party routes expect.
    ///
    /// Reproduces `LoopbackHTTP.HTTPRequest.parse`'s own semantics deliberately:
    /// lowercased names and last-wins on duplicates. The lossy behaviour is
    /// correct HERE — this value only ever reaches the third-party routes, which
    /// must keep the legacy parser's behaviour. The lossless
    /// view is kept separately for the MAC check.
    static func collapsed(_ strict: StrictHTTPRequest) -> HTTPRequest {
        var headers: [String: String] = [:]
        for field in strict.headers { headers[field.name] = field.value }
        let path: String
        let query: String
        if let mark = strict.requestTarget.firstIndex(of: "?") {
            path = String(strict.requestTarget[strict.requestTarget.startIndex..<mark])
            query = String(strict.requestTarget[strict.requestTarget.index(after: mark)...])
        } else {
            path = strict.requestTarget
            query = ""
        }
        return HTTPRequest(
            method: strict.method, path: path, query: query, headers: headers, body: strict.body
        )
    }

    /// Route one request on the authenticated first-party lane.
    ///
    /// Only three targets exist: the two handshake steps and the request lane
    /// itself. Everything else under the subtree — GET, SSE, control, topology,
    /// unlock — is 404, because a side channel that skips the middleware is a
    /// side channel that skips authentication.
    static func routeFirstParty(
        _ request: StrictHTTPRequest,
        dispatcher: ARIA_MCPDispatcher,
        auth: FirstPartyAuthServer,
        applicationService: (any FirstPartyApplicationService)? = nil,
        estateHosts: [EstateHostStatus] = [],
        estateKit: GeniusLocusKit? = nil,
        managerSetupWindowOpener: (any ManagerSetupWindowOpener)? = nil
    ) async -> HTTPResponse {
        // Only POST exists on this lane.
        guard request.method == FirstPartyAuthProtocol.requestMethod else {
            return firstPartyError(status: 405, code: "method_not_allowed")
        }

        switch request.requestTarget {
        case ServingProfile.mootx01.challengePath:
            return await firstPartyChallenge(request, auth: auth)
        case ServingProfile.mootx01.establishPath:
            return await firstPartyEstablish(request, auth: auth)
        case ServingProfile.mootx01.requestPath:
            return await firstPartyDispatch(
                request, dispatcher: dispatcher, auth: auth,
                applicationService: applicationService,
                estateHosts: estateHosts, estateKit: estateKit,
                managerSetupWindowOpener: managerSetupWindowOpener
            )
        default:
            return firstPartyError(status: 404, code: "not_found")
        }
    }

    /// A bounded error response. Carries a short code and nothing else — never a
    /// proof, a MAC, a key, or an internal error's description.
    static func firstPartyError(status: Int, code: String) -> HTTPResponse {
        HTTPResponse(
            status: status,
            headers: ["Content-Type": "application/json"],
            body: Data(#"{"error":"\#(code)"}"#.utf8)
        )
    }
}
