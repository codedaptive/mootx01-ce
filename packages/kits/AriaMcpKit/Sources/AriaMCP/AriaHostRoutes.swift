import Foundation
import LoopbackHTTP
import ServingLib

struct AriaHostRoutes: ServingHostRoutes {
    let dispatcher: ARIA_MCPDispatcher
    let topologyReader: (@Sendable (String?) async -> Data?)?
    let estateHosts: [EstateHostStatus]

    func get(_ request: HTTPRequest) async -> HTTPResponse? {
        switch request.path {
        case "/api/graph":
            return await HTTPServer.graphSnapshot(topologyReader: topologyReader)
        case "/api/admin/estates":
            return await HTTPServer.adminEstatesRoute(dispatcher: dispatcher, estateHosts: estateHosts)
        case "/api/lattice":
            return await HTTPServer.latticeRoute(dispatcher: dispatcher)
        case "/api/control/grants":
            return await HTTPServer.controlGrants(dispatcher: dispatcher)
        default:
            return nil
        }
    }

    func post(_ request: HTTPRequest) async -> HTTPResponse? {
        switch request.path {
        case "/api/control/unlock":
            return await HTTPServer.controlUnlock(request: request, dispatcher: dispatcher)
        case "/api/control/lock":
            return await HTTPServer.controlLock(dispatcher: dispatcher)
        default:
            return nil
        }
    }
}
