import AriaMCPWire
import Foundation
import LoopbackHTTP
import Testing
@testable import MootCommunityDaemon
import ServingLib

private struct IdleBackend: ManagerLaneBackend {
    func isCommunityTool(_ name: String) -> Bool { false }
    func handle(_ request: JSONRPCRequest) async -> JSONRPCResponse? { nil }
    func latticeResponse() async -> HTTPResponse { HTTPResponse(status: 200) }
    func adminEstatesResponse() async -> HTTPResponse { HTTPResponse(status: 200) }
}

@Suite("ManagerLane listener construction")
struct ManagerLaneListenerTests {
    /// nil builds the listener with no deadline argument, as production does.
    @Test(arguments: [(nil, 15), (2, 2)] as [(Int?, Int)])
    func writeDeadlineIsSetAtConstruction(given: Int?, expected: Int) {
        let router = ManagerLaneRouter(gate: managerTestGate(), backend: IdleBackend())
        let directory = FileManager.default.temporaryDirectory
        let listener = given.map {
            ManagerLaneListener(router: router, portFileDirectory: directory, responseWriteDeadlineSeconds: $0)
        } ?? ManagerLaneListener(router: router, portFileDirectory: directory)
        #expect(listener.writeDeadlineSeconds == expected)
    }
}
