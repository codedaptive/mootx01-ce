import ArgumentParser
import MootInstallerCore
import Testing
@testable import mootx01

@Suite("DisableCommand parse failure")
struct DisableCommandParseFailureTests {
    @Test("parseFailure", arguments: [
        ("Unexpected end of file", "Error: parse settings.json: Unexpected end of file"),
        ("", "Error: parse settings.json: "),
    ])
    func parseFailure(detail: String, stderr: String) {
        let failure = DisableCommand.parseFailure(HarnessMemorySettingsParseError(detail: detail))
        #expect(failure.stderr == stderr)
        #expect(failure.exitCode.rawValue == 1)
    }
}
