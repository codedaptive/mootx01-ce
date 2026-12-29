// HarnessMemoryCLAUDETests.swift
//
// HarnessMemoryCLAUDE: sentinel block merge/remove, idempotence, file round trip.
//
// Part of the Harness Memory Mode tests; the family and its coverage are
// described in HarnessMemoryTestsSupport.swift.

import Testing
import Foundation
@testable import MootInstallerCore

// MARK: - HarnessMemoryCLAUDE tests

@Suite("HarnessMemoryCLAUDE")
struct HarnessMemoryCLAUDETests {

    @Test("mergeBlock appends block when absent")
    func mergeBlockAppends() {
        let initial = "# Existing content\n"
        let result = HarnessMemoryCLAUDE.mergeBlock(into: initial)
        #expect(result.contains(HarnessMemoryCLAUDE.beginMarker))
        #expect(result.contains(HarnessMemoryCLAUDE.endMarker))
        #expect(result.hasPrefix(initial))
    }

    @Test("mergeBlock is idempotent")
    func mergeBlockIdempotent() {
        let initial = "# Existing content\n"
        let once = HarnessMemoryCLAUDE.mergeBlock(into: initial)
        let twice = HarnessMemoryCLAUDE.mergeBlock(into: once)
        #expect(once == twice)
    }

    @Test("removeBlock removes our sentinel block")
    func removeBlockRemoves() {
        let initial = "# Before\n"
        let withBlock = HarnessMemoryCLAUDE.mergeBlock(into: initial)
        let result = HarnessMemoryCLAUDE.removeBlock(from: withBlock)
        #expect(!result.contains(HarnessMemoryCLAUDE.beginMarker))
        #expect(!result.contains(HarnessMemoryCLAUDE.endMarker))
        // Pre-existing content must survive.
        #expect(result.contains("# Before"))
    }

    @Test("removeBlock is idempotent: no-op when block absent")
    func removeBlockIdempotent() {
        let content = "# Some content\n"
        let result = HarnessMemoryCLAUDE.removeBlock(from: content)
        #expect(result == content)
    }

    @Test("hasBlock returns false when block absent")
    func hasBlockFalse() {
        #expect(!HarnessMemoryCLAUDE.hasBlock(in: "# Nothing here"))
    }

    @Test("hasBlock returns true when block present")
    func hasBlockTrue() {
        let content = HarnessMemoryCLAUDE.mergeBlock(into: "")
        #expect(HarnessMemoryCLAUDE.hasBlock(in: content))
    }

    @Test("enable + disable file round-trip")
    func fileRoundTrip() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let url = HarnessMemoryPaths.globalCLAUDEMDURL(homeDirectory: home)

        // Enable on a non-existent file.
        try HarnessMemoryCLAUDE.enable(at: url)
        #expect(FileManager.default.fileExists(atPath: url.path))
        let afterEnable = try String(contentsOf: url, encoding: .utf8)
        #expect(HarnessMemoryCLAUDE.hasBlock(in: afterEnable))

        // Disable removes the block.
        try HarnessMemoryCLAUDE.disable(at: url)
        let afterDisable = try String(contentsOf: url, encoding: .utf8)
        #expect(!HarnessMemoryCLAUDE.hasBlock(in: afterDisable))
    }

    @Test("enable on existing CLAUDE.md preserves pre-existing content")
    func enablePreservesExistingContent() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let url = HarnessMemoryPaths.globalCLAUDEMDURL(homeDirectory: home)
        try FileManager.default.createDirectory(
            at: url.deletingLastPathComponent(), withIntermediateDirectories: true
        )
        let existing = "# My rules\nDo the thing.\n"
        try existing.write(to: url, atomically: true, encoding: .utf8)

        try HarnessMemoryCLAUDE.enable(at: url)
        let result = try String(contentsOf: url, encoding: .utf8)
        #expect(result.contains("# My rules"))
        #expect(result.contains(HarnessMemoryCLAUDE.beginMarker))
    }
}
