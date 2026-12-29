import MootInstallerCore

extension DisableCommand {
    static func harnessStepLine(_ step: HarnessMemoryUninstall.Step, hookPath: String) -> String {
        switch step {
        case .settings: "  ✓ ~/.claude/settings.json restored (auto-memory re-enabled, hook removed)"
        case .hook: "  ✓ hook removed: \(hookPath)"
        case .claudeMD: "  ✓ memory-governance block removed from ~/.claude/CLAUDE.md"
        }
    }
}
