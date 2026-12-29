// HarnessMemoryHookTests.swift
//
// HarnessMemoryHook: script content, install/remove.
//
// Part of the Harness Memory Mode tests; the family and its coverage are
// described in HarnessMemoryTestsSupport.swift.

import Testing
import Foundation
@testable import MootInstallerCore

// MARK: - HarnessMemoryHook tests

@Suite("HarnessMemoryHook")
struct HarnessMemoryHookTests {

    @Test("scriptContent contains the binary path and exec invocation")
    func scriptContent() {
        let content = HarnessMemoryHook.scriptContent(binaryPath: "/home/user/.mootx01/bin/mootx01")
        #expect(content.contains("/home/user/.mootx01/bin/mootx01"))
        #expect(content.contains("hook-capture"))
        #expect(content.hasPrefix("#!/bin/sh"))
    }

    @Test("install writes executable script; remove deletes it")
    func installRemove() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let url = HarnessMemoryPaths.hookScriptURL(homeDirectory: home)

        try HarnessMemoryHook.install(at: url, binaryPath: "/usr/local/bin/mootx01")
        #expect(FileManager.default.fileExists(atPath: url.path))

        // Verify executable bit.
        let attrs = try FileManager.default.attributesOfItem(atPath: url.path)
        let perms = attrs[.posixPermissions] as? Int16 ?? 0
        #expect(perms & 0o111 != 0, "hook script must be executable (mode 0755)")

        #expect(try HarnessMemoryHook.remove(at: url) == true)
        #expect(!FileManager.default.fileExists(atPath: url.path))
    }

    @Test("remove returns false when nothing is at the path")
    func removeNoopWhenAbsent() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let url = HarnessMemoryPaths.hookScriptURL(homeDirectory: home)
        #expect(try HarnessMemoryHook.remove(at: url) == false)
    }

    @Test("remove leaves a directory at the hook path and throws naming it")
    func removeRefusesDirectory() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let url = HarnessMemoryPaths.hookScriptURL(homeDirectory: dir.appendingPathComponent("home"))
        let inside = url.appendingPathComponent("keep.txt")
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        try Data("kept".utf8).write(to: inside)

        #expect(throws: HarnessMemoryHookDirectoryError(path: url.path)) {
            try HarnessMemoryHook.remove(at: url)
        }
        #expect(try String(contentsOf: inside, encoding: .utf8) == "kept")
    }
}
