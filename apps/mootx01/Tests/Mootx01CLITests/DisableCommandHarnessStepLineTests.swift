import MootInstallerCore
import Testing
@testable import mootx01

@Suite("Disable harness-memory step lines")
struct DisableCommandHarnessStepLineTests {
    @Test("harnessStepLine", arguments: [
        (HarnessMemoryUninstall.Step.settings,
         "  ✓ ~/.claude/settings.json restored (auto-memory re-enabled, hook removed)"),
        (.hook, "  ✓ hook removed: /h/.claude/hooks/capture-harness-memory.sh"),
        (.claudeMD, "  ✓ memory-governance block removed from ~/.claude/CLAUDE.md"),
    ])
    func harnessStepLine(step: HarnessMemoryUninstall.Step, expected: String) {
        #expect(DisableCommand.harnessStepLine(step, hookPath: "/h/.claude/hooks/capture-harness-memory.sh") == expected)
    }
}
