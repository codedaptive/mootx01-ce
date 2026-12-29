import Foundation

extension ObsidianAdapter {
    /// Drop one trailing `.md` (compared by bytes) from a vault-relative path.
    static func dropMarkdownExtension(_ path: String) -> String {
        hasMarkdownSuffix(path) ? String(Substring(path.utf8.dropLast(3))) : path
    }
}
