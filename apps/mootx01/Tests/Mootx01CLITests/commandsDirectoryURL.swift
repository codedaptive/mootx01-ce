// commandsDirectoryURL.swift
//
// The `Sources/mootx01/Commands` folder shared by the source-text tests that read the
// command sources (EncryptionPendingNoticeTests, InstallStaleDeclarationKeyProviderSourceTests).

#if os(macOS)
import Foundation

/// `Sources/mootx01/Commands`, resolved from this test file.
var commandsDirectoryURL: URL {
    URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent()   // Mootx01CLITests
        .deletingLastPathComponent()   // Tests
        .deletingLastPathComponent()   // apps/mootx01
        .appendingPathComponent("Sources/mootx01/Commands")
}
#endif
