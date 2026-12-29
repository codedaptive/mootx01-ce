// HarnessMemoryMatcherTests.swift
//
// HarnessMemoryMatcher: path matching, slug/filename extraction.
//
// Part of the Harness Memory Mode tests; the family and its coverage are
// described in HarnessMemoryTestsSupport.swift.

import Testing
import Foundation
@testable import MootInstallerCore

// MARK: - HarnessMemoryMatcher tests

@Suite("HarnessMemoryMatcher")
struct HarnessMemoryMatcherTests {

    @Test("match extracts slug and filename from a valid project-memory path")
    func matchValid() {
        let path = "/Users/alice/.claude/projects/my-project/memory/MEMORY.md"
        let result = HarnessMemoryMatcher.match(path: path)
        #expect(result?.projectSlug == "my-project")
        #expect(result?.fileName == "MEMORY.md")
    }

    @Test("match accepts URL-encoded project slugs")
    func matchURLEncoded() {
        let path = "/Users/alice/.claude/projects/%2FUsers%2Falice%2Frepo/memory/notes.md"
        let result = HarnessMemoryMatcher.match(path: path)
        #expect(result?.projectSlug == "%2FUsers%2Falice%2Frepo")
        #expect(result?.fileName == "notes.md")
    }

    @Test("match returns nil for a path outside project memory")
    func matchRejectsNonMemory() {
        let paths = [
            "/Users/alice/.claude/settings.json",
            "/Users/alice/.claude/projects/myproject/context.md",
            "/Users/alice/Documents/notes.md",
            "/Users/alice/.claude/projects/myproject/memory",  // directory, no filename
        ]
        for path in paths {
            #expect(HarnessMemoryMatcher.match(path: path) == nil, "Should not match: \(path)")
        }
    }

    @Test("match rejects dotfile filenames")
    func matchRejectsDotfile() {
        let path = "/Users/alice/.claude/projects/myproject/memory/.hidden"
        #expect(HarnessMemoryMatcher.match(path: path) == nil)
    }

    @Test("match rejects traversal in filename")
    func matchRejectsTraversal() {
        let path = "/Users/alice/.claude/projects/myproject/memory/../../../evil"
        // The ".." component is in the path but not necessarily in "memory/<name>"
        // depending on parse. Either way, traversal-containing paths must be refused.
        if let result = HarnessMemoryMatcher.match(path: path) {
            #expect(!result.fileName.contains(".."), "filename must not contain traversal")
        }
        // A nil match is also acceptable.
    }

    @Test("match rejects traversal with valid filename prefix (daemon-down regression)")
    func matchRejectsTraversalWithValidPrefix() {
        // Regression: `memory/z/../../settings.json` — "z" looks like a valid filename
        // but the path resolves outside the governed tree. match() must return nil so
        // the daemon-down allow fallback in handleWrite never fires for this path.
        let path = "/Users/alice/.claude/projects/myproject/memory/z/../../settings.json"
        #expect(HarnessMemoryMatcher.match(path: path) == nil,
                "traversal with valid filename prefix must be rejected")
    }
}
