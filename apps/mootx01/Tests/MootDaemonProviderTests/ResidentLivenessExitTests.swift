import AriaMCP
import Foundation
import MootDaemonProvider
import Testing
import ServingLib

private final class LivenessEvents: @unchecked Sendable {
    private let lock = NSLock()
    private var storage: [String] = []

    func append(_ event: String) { lock.withLock { storage.append(event) } }
    var value: [String] { lock.withLock { storage } }
}

@Suite struct ResidentLivenessExitTests {
    private let failure = GateLivenessFailure(
        bound: .seconds(900), stalledFor: .seconds(912), maxConcurrent: 64, maxQueued: 256)
    private let reason = "gate-liveness: no request completed for 912s with the request gate full (bound 900s, maxConcurrent 64, maxQueued 256)"

    @Test func reasonUsesWholeSeconds() {
        #expect(ResidentLivenessExit.reason(failure) == reason)
        let fractional = GateLivenessFailure(
            bound: .seconds(900), stalledFor: .milliseconds(900_999), maxConcurrent: 64, maxQueued: 256)
        #expect(ResidentLivenessExit.reason(fractional) == "gate-liveness: no request completed for 900s with the request gate full (bound 900s, maxConcurrent 64, maxQueued 256)")
    }

    @Test func exitCodeIsRestartCode() {
        #expect(ResidentLivenessExit.exitCode == 75)
    }

    @Test func lastExitReportIsSortedSingleLineJSON() {
        #expect(ResidentLivenessExit.lastExitReport(reason: "r", moduleDigest: "d") == #"{"mode":"resident","moduleDigest":"d","outcome":"gate-liveness-exit","reason":"r"}"#)
    }

    @Test func lastExitReportEscapesQuotes() {
        #expect(ResidentLivenessExit.lastExitReport(reason: #"say "hello""#, moduleDigest: "d") == #"{"mode":"resident","moduleDigest":"d","outcome":"gate-liveness-exit","reason":"say \"hello\""}"#)
    }

    @Test func endLogsReportsRemovesAndTerminatesInOrder() {
        let events = LivenessEvents()
        let first = URL(fileURLWithPath: "/markers/first")
        let second = URL(fileURLWithPath: "/markers/second")
        let configuration = ResidentLivenessExit.Configuration(host: "h", markers: [first, second])
        let effects = ResidentLivenessExit.Effects(
            handOff: { _ in events.append("handOff") },
            log: { events.append("log: \($0)") },
            writeReport: { events.append("report: \($0)") },
            removeFile: { events.append("remove: \($0.path)") },
            terminate: { events.append("terminate: \($0)") })
        ResidentLivenessExit.end(after: failure, configuration: configuration, effects: effects)
        #expect(events.value == [
            "log: h fatal: gate-liveness: no request completed for 912s with the request gate full (bound 900s, maxConcurrent 64, maxQueued 256); exiting 75 so launchd restarts it",
            #"report: {"mode":"resident","moduleDigest":"\#(ProviderSelfReport.moduleDigest())","outcome":"gate-liveness-exit","reason":"gate-liveness: no request completed for 912s with the request gate full (bound 900s, maxConcurrent 64, maxQueued 256)"}"#,
            "remove: /markers/first", "remove: /markers/second", "terminate: 75",
        ])
    }

    @Test func endWithoutMarkersStillReportsAndTerminates() {
        let events = LivenessEvents()
        let configuration = ResidentLivenessExit.Configuration(host: "h", markers: [])
        let effects = ResidentLivenessExit.Effects(
            handOff: { _ in events.append("handOff") },
            log: { events.append("log: \($0)") },
            writeReport: { events.append("report: \($0)") },
            removeFile: { events.append("remove: \($0.path)") },
            terminate: { events.append("terminate: \($0)") })
        ResidentLivenessExit.end(after: failure, configuration: configuration, effects: effects)
        #expect(events.value == [
            "log: h fatal: gate-liveness: no request completed for 912s with the request gate full (bound 900s, maxConcurrent 64, maxQueued 256); exiting 75 so launchd restarts it",
            #"report: {"mode":"resident","moduleDigest":"\#(ProviderSelfReport.moduleDigest())","outcome":"gate-liveness-exit","reason":"gate-liveness: no request completed for 912s with the request gate full (bound 900s, maxConcurrent 64, maxQueued 256)"}"#,
            "terminate: 75",
        ])
    }
}
