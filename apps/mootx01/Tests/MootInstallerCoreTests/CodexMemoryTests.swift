// CodexMemoryTests.swift
//
// The Codex memory suite and the sandbox helper its parts share. The tests live in
// CodexMemoryTests+<symbol>.swift beside this file.

import Foundation
import Testing
@testable import MootInstallerCore

@Suite("Codex memory")
struct CodexMemoryTests {
    func sandbox() throws -> URL {
        let url = FileManager.default.temporaryDirectory
            .appendingPathComponent("codex-memory-test-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        return url
    }
}
