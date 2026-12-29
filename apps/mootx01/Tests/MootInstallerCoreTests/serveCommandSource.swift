// serveCommandSource.swift — MootInstallerCoreTests
// The lines of ServeCommand.swift, read by path for the ServeFrozenGateTests and ServeInMemoryGateTests source checks.

import Foundation

func serveCommandSource() throws -> [String] {
    let here = URL(fileURLWithPath: #filePath)
    let source = here
        .deletingLastPathComponent()   // strip the file name
        .deletingLastPathComponent()   // MootInstallerCoreTests
        .deletingLastPathComponent()   // Tests
        .appendingPathComponent("Sources/mootx01/Commands/ServeCommand.swift")
    return try String(contentsOf: source, encoding: .utf8)
        .split(separator: "\n", omittingEmptySubsequences: false)
        .map(String.init)
}
