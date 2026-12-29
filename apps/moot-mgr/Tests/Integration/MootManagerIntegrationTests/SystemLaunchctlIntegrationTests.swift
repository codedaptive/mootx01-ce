import Foundation
import Testing
@testable import MootManager

@Suite struct SystemLaunchctlIntegrationTests {
    @Test func outputCapTerminatesYes() async {
        let runner = SystemLaunchctl(executablePath: "/usr/bin/yes", timeout: 10, outputCap: 1024)
        #expect(await runner.run([]) == .outputTooLarge)
    }
    @Test func stderrIsNotCaptured() async {
        let runner = SystemLaunchctl(executablePath: "/bin/ls", timeout: 10, outputCap: 1024)
        let result = await runner.run(["/this-path-does-not-exist-moot-mgr-test"])
        guard case let .exited(status, output) = result else { Issue.record("expected exit"); return }
        #expect(status != 0)
        #expect(output == "")
    }
    @Test func stdoutIsCaptured() async {
        let runner = SystemLaunchctl(executablePath: "/bin/echo", timeout: 10, outputCap: 1024)
        #expect(await runner.run(["hello"]) == .exited(status: 0, output: "hello\n"))
    }
    @Test func missingExecutableFails() async {
        let runner = SystemLaunchctl(executablePath: "/no-such-moot-mgr-executable", timeout: 10, outputCap: 1024)
        #expect(await runner.run([]) == .launchFailed)
    }
}
