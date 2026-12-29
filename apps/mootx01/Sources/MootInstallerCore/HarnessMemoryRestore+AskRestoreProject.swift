import Foundation

extension HarnessMemoryRestore {
    static func askRestoreProject(
        slug: String,
        fileCount: Int,
        readLine: () -> String?,
        write: (String) -> Void
    ) -> Bool {
        write("  Restore \(fileCount) memory file(s) to project '\(slug)'? [y/N] ")
        guard PromptAnswer(yesNo: readLine() ?? "") == .yes else {
            write("  Skipped '\(slug)'\n")
            return false
        }
        return true
    }
}
