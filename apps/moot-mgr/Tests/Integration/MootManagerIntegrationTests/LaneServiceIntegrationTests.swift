import Foundation
import Testing
@testable import MootManager
@testable import MootManagerTestSupport

@Suite struct LaneServiceIntegrationTests {
    private let target = DaemonServiceTarget(uid: 501, label: "test.service.label", homePath: "/Users/someone")
    private let routes = [("GET", "/api/lane/service"), ("POST", "/api/lane/service/start"), ("POST", "/api/lane/service/stop")]

    @Test func gateRejectsMissingTokenAndCrossSiteOrigin() async throws {
        let stub = StubLaunchctl()
        let manager = DaemonServiceManager(launchctl: stub, target: target, fileExists: { _ in false })
        let (api, _) = LaneEstateRouteTestSupport.makeAPI(LaneRouteSeamTransport(), daemonService: manager)
        try await api.start()
        defer { Task { await api.stop() } }
        for (method, path) in routes {
            let missing = try await loopbackHTTP(port: api.boundPort(), method: method, path: path, body: Data("{}".utf8))
            #expect(missing.status == 401)
            let foreign = try await loopbackHTTP(port: api.boundPort(), method: method, path: path, headers: ["Authorization": "Bearer \(LaneEstateRouteTestSupport.token)", "Origin": "https://evil.example"], body: Data("{}".utf8))
            #expect(foreign.status == 403)
        }
        #expect(await stub.recorded().isEmpty)
    }

    @Test func strictPostBodies() async throws {
        let stub = StubLaunchctl()
        let manager = DaemonServiceManager(launchctl: stub, target: target, fileExists: { _ in false })
        let (api, _) = LaneEstateRouteTestSupport.makeAPI(LaneRouteSeamTransport(), daemonService: manager)
        try await api.start()
        defer { Task { await api.stop() } }
        for path in ["/api/lane/service/start", "/api/lane/service/stop"] {
            for body in [#"{"extra":"x"}"#, "", "[]"] {
                let response = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: path, headers: LaneEstateRouteTestSupport.headers, body: Data(body.utf8))
                #expect(response.status == 400)
                #expect(try LaneEstateRouteTestSupport.object(response) == ["error": "invalid_request"] as NSDictionary)
            }
        }
        #expect(await stub.recorded().isEmpty)
    }

    @Test func stateStartStopUseExactCallsAndPayloads() async throws {
        let stub = StubLaunchctl()
        await stub.set("print", outcome: .exited(status: 113, output: ""))
        let manager = DaemonServiceManager(launchctl: stub, target: target, fileExists: { _ in true })
        let (api, _) = LaneEstateRouteTestSupport.makeAPI(LaneRouteSeamTransport(), daemonService: manager)
        try await api.start()
        defer { Task { await api.stop() } }
        let state = try await loopbackHTTP(port: api.boundPort(), method: "GET", path: "/api/lane/service", headers: LaneEstateRouteTestSupport.headers)
        #expect(state.status == 200)
        #expect(try LaneEstateRouteTestSupport.object(state) == ["loaded": false, "running": false] as NSDictionary)
        #expect(await stub.recorded() == [["print", "gui/501/test.service.label"]])
        let start = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/service/start", headers: LaneEstateRouteTestSupport.headers, body: Data("{}".utf8))
        #expect(start.status == 200)
        #expect(try LaneEstateRouteTestSupport.object(start) == ["action": "start"] as NSDictionary)
        #expect(await stub.recorded() == [["print", "gui/501/test.service.label"], ["print", "gui/501/test.service.label"], ["bootstrap", "gui/501", "/Users/someone/Library/LaunchAgents/test.service.label.plist"], ["kickstart", "gui/501/test.service.label"]])
        let stop = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/service/stop", headers: LaneEstateRouteTestSupport.headers, body: Data("{}".utf8))
        #expect(stop.status == 200)
        #expect(try LaneEstateRouteTestSupport.object(stop) == ["action": "stop"] as NSDictionary)
        #expect(await stub.recorded() == [["print", "gui/501/test.service.label"], ["print", "gui/501/test.service.label"], ["bootstrap", "gui/501", "/Users/someone/Library/LaunchAgents/test.service.label.plist"], ["kickstart", "gui/501/test.service.label"], ["bootout", "gui/501/test.service.label"]])
    }

    @Test func failureIsFiltered() async throws {
        let stub = StubLaunchctl()
        await stub.set("print", outcome: .exited(status: 5, output: "PRIVATE_LAUNCHCTL_MARKER"))
        let manager = DaemonServiceManager(launchctl: stub, target: target, fileExists: { _ in false })
        let (api, _) = LaneEstateRouteTestSupport.makeAPI(LaneRouteSeamTransport(), daemonService: manager)
        try await api.start()
        defer { Task { await api.stop() } }
        let response = try await loopbackHTTP(port: api.boundPort(), method: "GET", path: "/api/lane/service", headers: LaneEstateRouteTestSupport.headers)
        #expect(response.status == 502)
        #expect(try LaneEstateRouteTestSupport.object(response) == ["error": "launchctl_failed"] as NSDictionary)
        #expect(!response.body.contains("PRIVATE_LAUNCHCTL_MARKER"))
        #expect(await stub.recorded() == [["print", "gui/501/test.service.label"]])
    }

    @Test func overlappingStartsReturnBusy() async throws {
        let stub = StubLaunchctl()
        await stub.set("print", outcome: .exited(status: 0, output: "\tstate = running\n"))
        await stub.hold("print")
        let manager = DaemonServiceManager(launchctl: stub, target: target, fileExists: { _ in false })
        let (api, _) = LaneEstateRouteTestSupport.makeAPI(LaneRouteSeamTransport(), daemonService: manager)
        try await api.start()
        defer { Task { await api.stop() } }
        let port = await api.boundPort()
        let first = Task { try await loopbackHTTP(port: port, method: "POST", path: "/api/lane/service/start", headers: LaneEstateRouteTestSupport.headers, body: Data("{}".utf8)) }
        await stub.waitUntilHeld()
        let second = try await loopbackHTTP(port: port, method: "POST", path: "/api/lane/service/start", headers: LaneEstateRouteTestSupport.headers, body: Data("{}".utf8))
        #expect(second.status == 409)
        #expect(try LaneEstateRouteTestSupport.object(second) == ["error": "service_busy"] as NSDictionary)
        #expect(await stub.recorded() == [["print", "gui/501/test.service.label"]])
        await stub.release()
        let completed = try await first.value
        #expect(completed.status == 200)
        #expect(try LaneEstateRouteTestSupport.object(completed) == ["action": "start"] as NSDictionary)
    }

    @Test func wrongMethodsReturn405() async throws {
        let stub = StubLaunchctl()
        let manager = DaemonServiceManager(launchctl: stub, target: target, fileExists: { _ in false })
        let (api, _) = LaneEstateRouteTestSupport.makeAPI(LaneRouteSeamTransport(), daemonService: manager)
        try await api.start()
        defer { Task { await api.stop() } }
        for (method, path) in routes {
            let response = try await loopbackHTTP(port: api.boundPort(), method: method == "GET" ? "POST" : "GET", path: path, headers: LaneEstateRouteTestSupport.headers)
            #expect(response.status == 405)
        }
        #expect(await stub.recorded().isEmpty)
    }
}
