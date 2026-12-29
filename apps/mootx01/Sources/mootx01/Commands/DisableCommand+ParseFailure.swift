import ArgumentParser
import MootInstallerCore

extension DisableCommand {
    static func parseFailure(_ error: HarnessMemorySettingsParseError) -> (stderr: String, exitCode: ExitCode) {
        ("Error: parse settings.json: \(error.detail)", ExitCode.failure)
    }
}
