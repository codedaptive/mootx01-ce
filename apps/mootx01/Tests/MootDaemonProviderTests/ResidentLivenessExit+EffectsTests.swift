import AriaMCP
import Foundation
import MootDaemonProvider
import Testing
import ServingLib

private struct WriteFailure: Error, CustomStringConvertible {
    var description: String { "closed stdout" }
}

private final class EffectsRecording: @unchecked Sendable {
    private let lock = NSLock()
    private var entries: [String] = []
    private var bytes: [Data] = []
    private var pending: (@Sendable () -> Void)?
    func record(_ value: String) { lock.withLock { entries.append(value) } }
    func write(_ value: Data) { lock.withLock { bytes.append(value) } }
    func detach(_ work: @escaping @Sendable () -> Void) { lock.withLock { pending = work; entries.append("detached") } }
    func runPending() { let work = lock.withLock { pending }; work?() }
    var events: [String] { lock.withLock { entries } }
    var data: [Data] { lock.withLock { bytes } }
}

@Suite struct ResidentLivenessExitEffectsTests {
    @Test func reportWritesOneNewlineWithoutLogging() {
        let rec = EffectsRecording()
        let effects = ResidentLivenessExit.Effects.live(detach: { rec.detach($0) }, logLine: { rec.record($0) }, writeStandardOutput: { rec.write($0) }, removeItem: { _ in }, exitProcess: { _ in })
        effects.writeReport("x")
        #expect(rec.data == [Data("x\n".utf8)])
        #expect(rec.events.isEmpty)
    }

    @Test func reportWriteFailureIsLoggedAndReturns() {
        let rec = EffectsRecording()
        let effects = ResidentLivenessExit.Effects.live(detach: { _ in }, logLine: { rec.record($0) }, writeStandardOutput: { _ in throw WriteFailure() }, removeItem: { _ in }, exitProcess: { _ in })
        effects.writeReport("x")
        #expect(rec.events == ["gate-liveness: last-exit report not written: closed stdout"])
    }

    @Test func missingMarkerIsSilent() {
        let rec = EffectsRecording()
        let effects = ResidentLivenessExit.Effects.live(detach: { _ in }, logLine: { rec.record($0) }, writeStandardOutput: { _ in }, removeItem: { _ in throw CocoaError(.fileNoSuchFile) }, exitProcess: { _ in })
        effects.removeFile(URL(fileURLWithPath: "/markers/missing"))
        #expect(rec.events.isEmpty)
    }

    @Test func otherMarkerFailureIsLogged() {
        let rec = EffectsRecording()
        let effects = ResidentLivenessExit.Effects.live(detach: { _ in }, logLine: { rec.record($0) }, writeStandardOutput: { _ in }, removeItem: { _ in throw WriteFailure() }, exitProcess: { _ in })
        effects.removeFile(URL(fileURLWithPath: "/markers/first"))
        #expect(rec.events == ["gate-liveness: marker not removed: /markers/first: closed stdout"])
    }

    @Test func handOffDelegatesWorkAndTerminatePassesCode() {
        let rec = EffectsRecording()
        let effects = ResidentLivenessExit.Effects.live(detach: { rec.detach($0) }, logLine: { rec.record($0) }, writeStandardOutput: { _ in }, removeItem: { _ in }, exitProcess: { rec.record("exit \($0)") })
        effects.handOff { rec.record("work") }
        #expect(rec.events == ["detached"])
        rec.runPending()
        effects.terminate(75)
        #expect(rec.events == ["detached", "work", "exit 75"])
    }

    @Test func failedReportDoesNotPreventMarkerRemovalOrExit() {
        let rec = EffectsRecording()
        let effects = ResidentLivenessExit.Effects.live(detach: { _ in }, logLine: { rec.record($0) }, writeStandardOutput: { _ in throw WriteFailure() }, removeItem: { rec.record("remove \($0.path)") }, exitProcess: { rec.record("exit \($0)") })
        let failure = GateLivenessFailure(bound: .seconds(900), stalledFor: .seconds(930), maxConcurrent: 1, maxQueued: 0)
        ResidentLivenessExit.end(after: failure, configuration: .init(host: "h", markers: [URL(fileURLWithPath: "/markers/one"), URL(fileURLWithPath: "/markers/two")]), effects: effects)
        #expect(rec.events == [
            "h fatal: gate-liveness: no request completed for 930s with the request gate full (bound 900s, maxConcurrent 1, maxQueued 0); exiting 75 so launchd restarts it",
            "gate-liveness: last-exit report not written: closed stdout",
            "remove /markers/one", "remove /markers/two", "exit 75",
        ])
    }
}
