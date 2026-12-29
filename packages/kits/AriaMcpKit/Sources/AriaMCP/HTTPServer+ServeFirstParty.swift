import Foundation
import GeniusLocusKit
import LoopbackHTTP

extension HTTPServer {
    static func serveFirstParty(
        _ fd: Int32,
        raw: Data,
        maxBodyBytes: Int,
        dispatcher: ARIA_MCPDispatcher,
        auth: FirstPartyAuthServer,
        applicationService: (any FirstPartyApplicationService)?,
        estateHosts: [EstateHostStatus],
        estateKit: GeniusLocusKit?,
        managerSetupWindowOpener: (any ManagerSetupWindowOpener)?
    ) async {
        let response: HTTPResponse
        if let strict = StrictHTTPParser.parse(raw, maxBodyBytes: maxBodyBytes) {
            response = await Self.routeFirstParty(
                strict, dispatcher: dispatcher, auth: auth,
                applicationService: applicationService,
                estateHosts: estateHosts, estateKit: estateKit,
                managerSetupWindowOpener: managerSetupWindowOpener
            )
        } else {
            response = Self.firstPartyError(status: 400, code: "bad_request")
        }
        Self.recordResponseCounters(status: response.status)
        response.send(fd: fd)
    }
}
