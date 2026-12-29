import Testing
@testable import MootManager
@testable import MootManagerTestSupport

@Suite struct StubLaunchctlTests {
    @Test func holdsUntilReleased() async {
        let stub = StubLaunchctl()
        await stub.hold("print")
        let task = Task { await stub.run(["print", "a"]) }
        await stub.waitUntilHeld()
        #expect(await stub.recorded() == [["print", "a"]])
        await stub.release()
        #expect(await task.value == .exited(status: 0, output: ""))
    }
}
