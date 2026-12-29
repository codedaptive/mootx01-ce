// HarnessMemoryMatcher.swift
//
// Harness Memory Mode: hook-capture path matching. Overview: HarnessMemoryPaths.swift.

import Foundation

/// Pattern matching for the hook-capture command: decides whether a write
/// target is a Claude Code project memory file that should be intercepted.
public enum HarnessMemoryMatcher {

    /// Returns the `(projectSlug, fileName)` pair if `path` matches
    /// `<any>/.claude/projects/<slug>/memory/<name>`, otherwise returns nil.
    ///
    /// Matching is path-component based, not regex, so no traversal escapes.
    /// Hidden components (dotfiles) in the slug or filename are rejected.
    /// The filename must be the final path component — paths with additional
    /// segments after the filename (e.g. traversal sequences like `z/../../..`)
    /// are rejected so the daemon-down allow fallback cannot fire for targets
    /// the harness does not fully govern.
    public static func match(path: String) -> (projectSlug: String, fileName: String)? {
        let components = path.components(separatedBy: "/")
        // Minimum: ..., ".claude", "projects", "<slug>", "memory", "<name>"
        guard components.count >= 5 else { return nil }

        // Walk backward to find "memory" with a filename after it.
        for i in stride(from: components.count - 2, through: 3, by: -1) {
            guard components[i] == "memory" else { continue }
            // Require the filename to be the LAST component. If there are additional
            // segments after it (e.g. `memory/z/../../settings.json`), the path
            // resolves outside the governed tree and must not receive an explicit
            // allow — fall through to normal permission handling.
            guard i + 1 == components.count - 1 else { return nil }
            let fileName = components[i + 1]
            let slug = components[i - 1]
            // Sanity: the component before slug should be "projects", and before
            // that should be ".claude". Enforce to avoid false matches on paths
            // that happen to contain a "memory" component.
            guard i >= 3,
                  components[i - 2] == "projects",
                  components[i - 3] == ".claude" else { continue }
            guard !HarnessMemoryPaths.isHiddenOrTraversal(fileName),
                  !HarnessMemoryPaths.isHiddenOrTraversal(slug) else { return nil }
            return (projectSlug: slug, fileName: fileName)
        }
        return nil
    }

    /// The teaching message shown when a write is intercepted and routed
    /// to the estate. Explains why and where to file directly next time.
    public static let teachingMessage = """
        Captured to the estate this time. \
        File directly with moot_file_memory \
        (location harness/<project>/<name>) — \
        direct filing gets semantic recall, temporal grading, \
        contradiction hunting, and linking this directory never had.
        """
}
