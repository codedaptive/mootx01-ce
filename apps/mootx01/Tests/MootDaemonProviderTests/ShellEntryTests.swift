import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

@Suite("Shell entry")
struct ShellEntryTests {

    @Test("resident without an injected loop reports unavailable and exits 4")
    func residentWithoutInjectionIsUnavailable() async throws {
        let (code, output) = await DaemonShellMain.runCollecting(arguments: ["resident"])
        #expect(code == 4)
        let report = try #require(try JSONSerialization.jsonObject(with: Data(output.utf8)) as? [String: Any])
        #expect(report["mode"] as? String == "resident")
        #expect(report["outcome"] as? String == "resident-unavailable")
        #expect(report["moduleDigest"] as? String == ProviderSelfReport.moduleDigest())
    }

    @Test("race grammar and the hold cap are refused before activation")
    func raceGrammarAndHoldCapRefused() async {
        let context = UUID().uuidString
        let invalid: [[String]] = [
            ["race", "--context", context, "--hold-ms", "60001"],
            ["race", "--context", context, "--hold-ms", "not-a-number"],
            ["race", "--context", context, "--hold-ms", "-1"],
            ["race", "--hold-ms", "0"],
            ["race", "--context"],
            ["race", "--context", context, "--hold-ms"],
            ["race", "--context", context, "--unknown"]
        ]
        for arguments in invalid {
            let (code, output) = await DaemonShellMain.runCollecting(arguments: arguments)
            #expect(code == 64, "invalid race arguments: \(arguments)")
            #expect(output.hasPrefix("usage: mootx01-daemon"))
        }
    }

    @Test("self-report mode emits exactly the canonical report")
    func selfReportMode() async {
        let (code, output) = await DaemonShellMain.runCollecting(arguments: ["self-report"])
        #expect(code == DaemonShellMain.ExitCode.success.rawValue)
        #expect(output == ProviderSelfReport.canonicalReport())
    }

    @Test("unknown arguments exit with usage before any side effect")
    func unknownArguments() async {
        let (code, _) = await DaemonShellMain.runCollecting(arguments: ["definitely-not-a-mode"])
        #expect(code == DaemonShellMain.ExitCode.usage.rawValue)
    }

    @Test("a race invocation with a malformed context is refused as usage")
    func malformedContextRefused() async {
        let (code, _) = await DaemonShellMain.runCollecting(arguments: ["race", "--context", "../not-a-uuid"])
        #expect(code == DaemonShellMain.ExitCode.usage.rawValue)
    }
}
