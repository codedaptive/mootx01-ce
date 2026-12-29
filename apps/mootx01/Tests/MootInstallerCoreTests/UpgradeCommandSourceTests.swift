// UpgradeCommandSourceTests.swift
// MootInstallerCoreTests
//
// Source-text invariants of the upgrade command: the tests read
// Sources/mootx01/Commands/UpgradeCommand.swift (and its neighbours) by a path
// found from #filePath, so every file of this suite stays directly in
// MootInstallerCoreTests. This file holds the suite and its source readers; the
// tests live in UpgradeCommandSourceTests+<topic>.swift beside it.

import Foundation
import Testing

@Suite("UpgradeCommand source invariants")
struct UpgradeCommandSourceTests {
    /// Resolve the UpgradeCommand.swift source file relative to this test file.
    static var commandSourceURL: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()   // MootInstallerCoreTests
            .deletingLastPathComponent()   // Tests
            .deletingLastPathComponent()   // apps/mootx01
            .appendingPathComponent("Sources/mootx01/Commands/UpgradeCommand.swift")
    }

    static var packageRootURL: URL {
        commandSourceURL
            .deletingLastPathComponent()   // Commands
            .deletingLastPathComponent()   // mootx01 target
            .deletingLastPathComponent()   // Sources
            .deletingLastPathComponent()   // package root
    }

    /// The source of the function whose declaration starts with `header` at four spaces of indent: the lines
    /// after the declaration, untrimmed, up to the function's closing brace at the same indent. Empty when the
    /// declaration is absent, so every check on the body fails.
    static func functionBody(in source: String, header: String) -> [String] {
        let lines = source.components(separatedBy: "\n")
        guard let start = lines.firstIndex(where: { $0.hasPrefix("    \(header)") }) else { return [] }
        return Array(lines[(start + 1)...].prefix(while: { $0 != "    }" }))
    }
}
