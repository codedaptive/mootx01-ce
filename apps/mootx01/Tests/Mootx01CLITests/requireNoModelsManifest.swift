// requireNoModelsManifest.swift
//
// The no-models-manifest precondition shared by the upgrade absent estate suite
// and the upgrade forwarding route suite.

#if os(macOS)
import Foundation
import Testing
@testable import mootx01

/// Assert the models step cannot fetch a package before entering the command.
func requireNoModelsManifest() throws {
    let executable = try #require(ModelsCommand.executableURL())
    try #require(!FileManager.default.fileExists(atPath: ModelsManifest.defaultURL(executableURL: executable).path))
}
#endif
