import Testing
import Foundation
@testable import MootInstallerCore

extension AgentPickerTests {
    struct PickRow: Sendable {
        let purpose: AgentPicker.Purpose
        let yes: Bool
        let interactive: Bool
        let picked: [String]
        let skipped: [String]
    }

    @Test("pick without a target returns the pre-checked clients when --yes or not interactive", arguments: [
        PickRow(purpose: .install, yes: true, interactive: true, picked: ["claude-code", "continue"], skipped: ["cline"]),
        PickRow(purpose: .install, yes: false, interactive: false, picked: ["claude-code", "continue"], skipped: ["cline"]),
        PickRow(purpose: .uninstall, yes: true, interactive: true, picked: ["continue"], skipped: ["claude-code", "cline"]),
        PickRow(purpose: .uninstall, yes: false, interactive: false, picked: ["continue"], skipped: ["claude-code", "cline"]),
    ])
    func pickNonInteractive(row: PickRow) throws {
        let home = makeSandboxHome()
        defer { cleanupSandbox(home) }
        try plantDetectedClaudeCodeAndWiredContinue(home)

        let ids = try AgentPicker.pick(
            yes: row.yes, target: nil, purpose: row.purpose, homeDirectory: home, interactive: row.interactive
        ).map(\.id)
        for id in row.picked {
            #expect(ids.contains(id), "\(id) should be picked")
        }
        for id in row.skipped {
            #expect(!ids.contains(id), "\(id) should not be picked")
        }
    }

    @Test("pick with yes=true and empty sandbox returns no relative-detectPath clients")
    func pickYesEmptySandboxRelativeOnly() throws {
        let home = makeSandboxHome()
        defer { cleanupSandbox(home) }

        let result = try AgentPicker.pick(yes: true, target: nil, purpose: .install, homeDirectory: home)
        let relativeDetectedIDs = result
            .filter { ($0.detectPath.map { !$0.hasPrefix("/") }) ?? false }
            .map { $0.id }
        #expect(!relativeDetectedIDs.contains("claude-code"))
        #expect(!relativeDetectedIDs.contains("continue"))
        #expect(!relativeDetectedIDs.contains("cline"))
    }

    struct PurposeRow: Sendable {
        let purpose: AgentPicker.Purpose
        let tag: String
        let checked: [String]
        let unchecked: [String]
    }

    @Test("Purpose pre-checks detected clients for install and wired clients for uninstall", arguments: [
        PurposeRow(purpose: .install, tag: " (detected)", checked: ["claude-code", "continue"], unchecked: ["cline"]),
        PurposeRow(purpose: .uninstall, tag: " (wired)", checked: ["continue"], unchecked: ["claude-code", "cline"]),
    ])
    func purposePreChecked(row: PurposeRow) throws {
        let home = makeSandboxHome()
        defer { cleanupSandbox(home) }

        try plantDetectedClaudeCodeAndWiredContinue(home)

        let ids = row.purpose.preChecked(all: MCPClients.supported, homeDirectory: home)
        for id in row.checked {
            #expect(ids.contains(id), "\(id) should be pre-checked")
        }
        for id in row.unchecked {
            #expect(!ids.contains(id), "\(id) should not be pre-checked")
        }
        #expect(row.purpose.preCheckTag == row.tag)
    }
}
