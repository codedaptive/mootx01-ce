import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore
import MootEstateOpen

struct CodexMemoryCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "codex-memory",
        abstract: "Inspect Codex memory posture or import Chronicle Markdown.",
        subcommands: [CodexMemoryDoctorCommand.self, CodexChronicleImportCommand.self]
    )
}
