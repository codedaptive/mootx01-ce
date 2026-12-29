import Testing
import Foundation
@testable import MootInstallerCore

extension AgentPickerTests {
    static func pickerFrame(tag: String, marks: String) -> String {
        let mark = Array(marks)
        return "Select agents to configure (numbers toggle, 'a' all, enter confirms):\n"
            + "   1. [\(mark[0])] Claude Code\(tag)\n   2. [\(mark[1])] Cline\n   3. [\(mark[2])] Continue (VS Code / JetBrains)\(tag)\n> "
    }
}
