import Testing
@testable import MootManager
@testable import MootManagerTestSupport

@Suite struct StubLaunchctlTests {
    @Test func recordsAndScriptsPerVerb() async {
        let stub = StubLaunchctl()
        await stub.set("print", outcome: .exited(status: 113, output: "missing"))
        await stub.set("bootout", outcome: .timedOut)
        #expect(await stub.run(["print", "a"]) == .exited(status: 113, output: "missing"))
        #expect(await stub.run(["kickstart", "b"]) == .exited(status: 0, output: ""))
        #expect(await stub.run(["bootout", "c"]) == .timedOut)
        #expect(await stub.recorded() == [["print", "a"], ["kickstart", "b"], ["bootout", "c"]])
    }
}
