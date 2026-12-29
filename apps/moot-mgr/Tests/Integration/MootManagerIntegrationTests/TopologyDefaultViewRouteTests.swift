import Foundation
import Testing
@testable import MootManager
@testable import MootManagerTestSupport

private let topologyToken = "0123456789abcdef0123456789abcdef"

struct TopologyRouteHost {
    let directory = FileManager.default.temporaryDirectory
        .appendingPathComponent("mm-topology-\(UUID().uuidString)", isDirectory: true)
    let daemonBase: String

    init(daemonBase: String? = nil) throws {
        self.daemonBase = try daemonBase ?? closedLoopbackDaemonBase()
    }

    func start() async throws -> ResidentHost {
        let estates = directory.appendingPathComponent("estates", isDirectory: true)
        let host = makeTestHost(config: ResidentHostConfig(
            manager: ManagerConfig(storeURL: directory.appendingPathComponent("stats.sqlite"), retentionWindow: 1000),
            httpPort: 0, controlToken: topologyToken,
            controlSocketPath: "/tmp/mm-tv-\(UUID().uuidString.prefix(8)).sock",
            estatesDirectory: estates, daemonBase: daemonBase,
            estateKeyService: testEstateKeyService(for: estates), postureSource: .defaultEstate))
        try await startTestHost(host)
        return host
    }
}

private func topologyJSON(_ response: LoopbackHTTPResponse) throws -> [String: Any] {
    try #require(JSONSerialization.jsonObject(with: Data(response.body.utf8)) as? [String: Any])
}

private func topologyPost(_ port: UInt16, path: String = "/api/control/topology/default-view",
                          body: String, authorized: Bool = true) async throws -> LoopbackHTTPResponse {
    try await loopbackHTTP(port: port, method: "POST", path: path,
        headers: authorized ? ["Authorization": "Bearer \(topologyToken)"] : [:],
        body: Data(body.utf8))
}

@Suite struct TopologyDefaultViewRouteTests {
    @Test func defaultViewConfigDefault() async throws {
        let fixture = try TopologyRouteHost()
        let host = try await fixture.start()
        defer { Task { await host.stop() } }
        let response = try await loopbackHTTP(port: await host.boundHTTPPort(), path: "/api/config")
        #expect(response.status == 200)
        #expect(try topologyJSON(response)["topologyDefaultView"] as? String == "b")
    }

    @Test func defaultViewControlRequiresToken() async throws {
        let fixture = try TopologyRouteHost()
        let host = try await fixture.start()
        defer { Task { await host.stop() } }
        let response = try await topologyPost(await host.boundHTTPPort(), body: #"{"view":"b"}"#, authorized: false)
        #expect(response.status == 401)
    }

    @Test(arguments: ["b", "a"])
    func defaultViewControlSetsKnownView(view: String) async throws {
        let fixture = try TopologyRouteHost()
        let host = try await fixture.start()
        defer { Task { await host.stop() } }
        let port = await host.boundHTTPPort()
        let response = try await topologyPost(port, body: #"{"view":"\#(view)"}"#)
        #expect(response.status == 200)
        let result = try topologyJSON(response)
        #expect(result["ok"] as? Bool == true)
        #expect(result["detail"] as? String == "topology default view: \(view)")
        let config = try await loopbackHTTP(port: port, path: "/api/config")
        #expect(config.status == 200)
        #expect(try topologyJSON(config)["topologyDefaultView"] as? String == view)
        let sidecar = try Data(contentsOf: fixture.directory.appendingPathComponent("stats-prefs.json"))
        let prefs = try #require(JSONSerialization.jsonObject(with: sidecar) as? [String: Any])
        #expect(prefs["topologyDefaultView"] as? String == view)
    }

    @Test(arguments: [#"{"view":"zz"}"#, #"{"view":"A"}"#, #"{}"#])
    func defaultViewControlRefusesUnknown(body: String) async throws {
        let fixture = try TopologyRouteHost()
        let host = try await fixture.start()
        defer { Task { await host.stop() } }
        let port = await host.boundHTTPPort()
        let before = try await loopbackHTTP(port: port, path: "/api/config")
        #expect(before.status == 200)
        #expect(try topologyJSON(before)["topologyDefaultView"] as? String == "b")
        let response = try await topologyPost(port, body: body)
        #expect(response.status == 400)
        let result = try topologyJSON(response)
        #expect(result["ok"] as? Bool == false)
        #expect(result["detail"] as? String == "unknown topology view")
        let after = try await loopbackHTTP(port: port, path: "/api/config")
        #expect(after.status == 200)
        #expect(try topologyJSON(after)["topologyDefaultView"] as? String == "b")
        #expect(!FileManager.default.fileExists(atPath: fixture.directory.appendingPathComponent("stats-prefs.json").path))
    }

    @Test func defaultViewSurvivesRestartWithRetention() async throws {
        let fixture = try TopologyRouteHost()
        let host = try await fixture.start()
        let port = await host.boundHTTPPort()
        let view = try await topologyPost(port, body: #"{"view":"a"}"#)
        #expect(view.status == 200)
        let retention = try await topologyPost(port, path: "/api/control/retention", body: #"{"seconds":3600}"#)
        #expect(retention.status == 200)
        let sidecar = try Data(contentsOf: fixture.directory.appendingPathComponent("stats-prefs.json"))
        let prefs = try #require(JSONSerialization.jsonObject(with: sidecar) as? [String: Any])
        #expect(prefs["topologyDefaultView"] as? String == "a")
        #expect(prefs["retentionWindow"] as? Double == 3600)
        await host.stop()
        let restarted = try await fixture.start()
        defer { Task { await restarted.stop() } }
        let response = try await loopbackHTTP(port: await restarted.boundHTTPPort(), path: "/api/config")
        #expect(response.status == 200)
        let config = try topologyJSON(response)
        #expect(config["topologyDefaultView"] as? String == "a")
        #expect(config["retentionSeconds"] as? Int == 3600)
    }
}
