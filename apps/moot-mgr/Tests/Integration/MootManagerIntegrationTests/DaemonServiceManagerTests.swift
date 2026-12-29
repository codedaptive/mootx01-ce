import Testing
@testable import MootManager
@testable import MootManagerTestSupport

@Suite struct DaemonServiceManagerTests {
    private let target = DaemonServiceTarget(uid: 501, label: "test.service.label", homePath: "/Users/someone")

    @Test func busyDoesNotQueueAndSlotIsReleased() async {
        let stub = StubLaunchctl()
        await stub.set("print", outcome: .exited(status: 0, output: "\tstate = running\n"))
        await stub.hold("print")
        let manager = DaemonServiceManager(launchctl: stub, target: target, fileExists: { _ in false })
        let first = Task { await manager.start() }
        await stub.waitUntilHeld()
        #expect(await manager.start() == .busy)
        #expect(await manager.stop() == .busy)
        #expect(await stub.recorded() == [["print", "gui/501/test.service.label"]])
        await stub.release()
        #expect(await first.value == nil)
        #expect(await manager.start() == nil)
        #expect(await stub.recorded() == [["print", "gui/501/test.service.label"], ["print", "gui/501/test.service.label"]])
    }
}
