// CodexChronicleImportCommand.swift
//
// `mootx01 codex-memory import-chronicle`: import Chronicle Markdown as unconfirmed memories.

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore
import MootEstateOpen

struct CodexChronicleImportCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "import-chronicle",
        abstract: "Import Codex Chronicle generated Markdown as unconfirmed MOOT memories."
    )

    @Flag(name: .long, help: "Confirm import without an interactive prompt.")
    var yes = false

    func run() async throws {
        let home = FileManager.default.homeDirectoryForCurrentUser
        let env = ProcessInfo.processInfo.environment
        let root = CodexMemoryPaths.chronicleRoot(homeDirectory: home, environment: env)
        let files = CodexChronicleImporter.markdownFiles(root: root)
        guard !files.isEmpty else {
            print("No Chronicle-generated Markdown found at \(root.path).")
            return
        }
        if !yes {
            print("Import \(files.count) Chronicle Markdown file(s) into MOOTx01 as unconfirmed memories? [y/N] ", terminator: "")
            guard PromptAnswer(yesNo: readLine() ?? "") == .yes else {
                print("Aborted.")
                throw ExitCode.failure
            }
        }
        let port = MootPaths.resolvedResidentPort(dataDir: EstateCatalog.configurationDirectory)
        let daemon = LiveDaemonClient(port: port)
        guard await daemon.ping() else {
            print("MOOTx01 daemon is not reachable on port \(port); no files were imported.")
            throw ExitCode.failure
        }
        let result = await CodexChronicleImporter.run(root: root, homeDirectory: home, daemon: daemon)
        print("Chronicle import: imported \(result.imported), duplicate \(result.duplicates), failed \(result.failed).")
        print("CODEX_HOME was read only; Chronicle screenshots and temporary capture data were not accessed.")
        if result.failed > 0 { throw ExitCode.failure }
    }
}
