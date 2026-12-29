// HarnessMemoryIngestTests.swift
//
// The suite and the fixture builders its parts share. The tests live in
// HarnessMemoryIngestTests+<behaviour>.swift beside this file.
//
// Part of the Harness Memory Mode tests; the family and its coverage are
// described in HarnessMemoryTestsSupport.swift.

import Testing
import Foundation
@testable import MootInstallerCore

// MARK: - HarnessMemoryIngest tests

@Suite("HarnessMemoryIngest")
struct HarnessMemoryIngestTests {

    // Build a sandbox with a fake ~/.claude/projects/<slug>/memory/ layout.
    func makeProjectFixture(
        slug: String,
        files: [(name: String, content: String)],
        home: URL,
        modificationDate: Date? = nil
    ) throws {
        let memoryDir = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
            .appendingPathComponent(slug, isDirectory: true)
            .appendingPathComponent("memory", isDirectory: true)
        try FileManager.default.createDirectory(at: memoryDir, withIntermediateDirectories: true)
        for (name, content) in files {
            let fileURL = memoryDir.appendingPathComponent(name)
            try content.write(to: fileURL, atomically: true, encoding: .utf8)
            if let date = modificationDate {
                try FileManager.default.setAttributes(
                    [.modificationDate: date], ofItemAtPath: fileURL.path
                )
            }
        }
    }

    // MARK: Re-enable: restored files carry their estate id in front matter

    func makeRestoredFile(
        slug: String, name: String, body: String, memoryId: String, home: URL
    ) throws -> URL {
        let onDisk = HarnessMemoryFrontMatter.inject(body, memoryId: memoryId)
        try makeProjectFixture(slug: slug, files: [(name, onDisk)], home: home)
        return HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
            .appendingPathComponent("\(slug)/memory/\(name)")
    }
}
