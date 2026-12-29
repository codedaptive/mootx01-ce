import Dispatch
import Foundation
import Testing
import MootInstallerCore

/// Joins the installer's polling wait to Foundation's real child reaping.
/// The time limit only stops a broken wait; no elapsed duration is an outcome.
@Suite("Installer process polling — real Foundation children", .timeLimit(.minutes(1)))
struct ProcessExitPollingTests {
    @Test("Polling preserves a child's nonzero exit status")
    func nonzeroExitStatusIsReaped() throws {
        let child = shell("exit 3")
        try child.run()
        child.waitUntilExitByPolling()

        #expect(!child.isRunning)
        #expect(child.terminationReason == .exit)
        #expect(child.terminationStatus == 3)
    }

    @Test("Polling preserves SIGKILL as an uncaught signal")
    func selfSIGKILLIsReaped() throws {
        let child = shell("kill -KILL $$")
        try child.run()
        child.waitUntilExitByPolling()

        #expect(!child.isRunning)
        #expect(child.terminationReason == .uncaughtSignal)
        #expect(child.terminationStatus == 9)
    }

    @Test("A detached task can launch, wait and read the child's exit")
    func detachedTaskReapsItsOwnChild() async throws {
        // The Process stays inside its task; no mutable child crosses executors.
        let result = try await Task.detached {
            let child = shell("exit 7")
            try child.run()
            child.waitUntilExitByPolling()
            return (child.terminationReason, child.terminationStatus, child.isRunning)
        }.value

        #expect(result.0 == .exit)
        #expect(result.1 == 7)
        #expect(!result.2)
    }

    @Test("An independently observed exit needs no second termination event")
    func alreadyExitedChildKeepsItsResult() throws {
        let child = shell("exit 11")
        let didExit = DispatchSemaphore(value: 0)
        child.terminationHandler = { _ in didExit.signal() }
        try child.run()
        // This is Foundation's termination notification, not the polling helper.
        // Its deadline is a functional watchdog, not a measured speed target.
        try #require(didExit.wait(timeout: .now() + 60) == .success,
                     "the launched child never delivered its termination notification")
        try #require(!child.isRunning)
        child.terminationHandler = nil

        child.waitUntilExitByPolling()

        #expect(child.terminationReason == .exit)
        #expect(child.terminationStatus == 11)
        #expect(!child.isRunning)
    }
}

private func shell(_ command: String) -> Process {
    let child = Process()
    child.executableURL = URL(fileURLWithPath: "/bin/sh")
    child.arguments = ["-c", command]
    child.standardInput = FileHandle.nullDevice
    child.standardOutput = FileHandle.nullDevice
    child.standardError = FileHandle.nullDevice
    return child
}
