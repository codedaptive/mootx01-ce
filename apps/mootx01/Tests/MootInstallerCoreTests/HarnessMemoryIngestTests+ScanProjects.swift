// HarnessMemoryIngestTests+ScanProjects.swift
//
// HarnessMemoryIngest.scanProjects: memory files grouped by slug, hidden files excluded.
// Part of the Harness Memory Mode tests; the suite is declared in HarnessMemoryIngestTests.swift.

import Testing
import Foundation
@testable import MootInstallerCore

extension HarnessMemoryIngestTests {

    @Test("scanProjects finds memory files grouped by project slug")
    func scanProjectsFindsFiles() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")

        try makeProjectFixture(slug: "proj-a", files: [("notes.md", "Hello"), ("MEMORY.md", "# Index")], home: home)
        try makeProjectFixture(slug: "proj-b", files: [("facts.md", "World")], home: home)

        let result = HarnessMemoryIngest.scanProjects(homeDirectory: home)
        #expect(result["proj-a"]?.count == 2)
        #expect(result["proj-b"]?.count == 1)
    }

    @Test("scanProjects excludes hidden files")
    func scanProjectsExcludesHidden() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        try makeProjectFixture(
            slug: "proj", files: [(".hidden", "x"), ("a..b", "z"), ("visible.md", "y")], home: home
        )
        try makeProjectFixture(slug: ".hidden-proj", files: [("note.md", "n")], home: home)
        try makeProjectFixture(slug: "only-hidden", files: [(".x", "x")], home: home)

        let result = HarnessMemoryIngest.scanProjects(homeDirectory: home)
        #expect(Set(result.keys) == ["proj"])
        #expect(result["proj"]?.map(\.lastPathComponent) == ["visible.md"])
    }

    @Test("scanProjects skips a symlinked project directory")
    func scanProjectsSkipsSymlinkedProjectDir() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        try makeProjectFixture(slug: "real-proj", files: [("a.md", "a")], home: home)
        let projectsURL = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
        try FileManager.default.createSymbolicLink(
            at: projectsURL.appendingPathComponent("linked"),
            withDestinationURL: projectsURL.appendingPathComponent("real-proj")
        )

        let result = HarnessMemoryIngest.scanProjects(homeDirectory: home)
        #expect(Set(result.keys) == ["real-proj"])
    }
}
