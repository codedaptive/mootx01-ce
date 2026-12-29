// HarnessMemoryFrontMatterTests.swift
//
// HarnessMemoryFrontMatter: the shared inject / strip vector (pinned in both ports),
// a second key beside moot_memory_id.
//
// Part of the Harness Memory Mode tests; the family and its coverage are
// described in HarnessMemoryTestsSupport.swift.

import Testing
import Foundation
@testable import MootInstallerCore

// MARK: - HarnessMemoryFrontMatter tests (shared vector, pinned in both ports)

@Suite("HarnessMemoryFrontMatter")
struct HarnessMemoryFrontMatterTests {

    private let vector1 = kMemoryFileBody
    private let vector2 = "---\nname: x\n---\nbody\n"
    private let vector3 = "# Memory Index\n"

    @Test("inject: block with metadata: gets the id line directly after metadata:")
    func injectAfterMetadata() {
        let out = HarnessMemoryFrontMatter.inject(vector1, memoryId: "abc")
        #expect(out == "---\nname: bob-viewport\ndescription: \"wide\"\nmetadata:\n  moot_memory_id: abc\n  node_type: memory\n  type: user\n  originSessionId: ca2fd6e7\n---\nbody\n")
        let lines = out.split(separator: "\n", omittingEmptySubsequences: false).map(String.init)
        #expect(lines.filter { $0 == "---" }.count == 2, "exactly one front matter document")
        #expect(lines.filter { $0 == "metadata:" }.count == 1)
        let topKeys = lines[1..<8].filter { !$0.hasPrefix("  ") }.map { String($0.split(separator: ":")[0]) }
        #expect(topKeys == ["name", "description", "metadata"])
        let metadataKeys = lines[1..<8].filter { $0.hasPrefix("  ") }.map {
            String($0.dropFirst(2).split(separator: ":")[0])
        }
        #expect(Set(metadataKeys) == ["moot_memory_id", "node_type", "type", "originSessionId"])
        let stripped = HarnessMemoryFrontMatter.strip(out)
        #expect(stripped.memoryId == "abc")
        #expect(stripped.body == vector1)
    }

    @Test("inject: block without metadata: gains metadata: and the id line before the closing fence")
    func injectBeforeClosingFence() {
        let out = HarnessMemoryFrontMatter.inject(vector2, memoryId: "abc")
        #expect(out == "---\nname: x\nmetadata:\n  moot_memory_id: abc\n---\nbody\n")
        let stripped = HarnessMemoryFrontMatter.strip(out)
        #expect(stripped.memoryId == "abc")
        #expect(stripped.body == vector2)
    }

    @Test("inject: no block (MEMORY.md) gains a four-line block holding only the id")
    func injectPrependsBlock() {
        let out = HarnessMemoryFrontMatter.inject(vector3, memoryId: "abc")
        #expect(out == "---\nmetadata:\n  moot_memory_id: abc\n---\n# Memory Index\n")
        let stripped = HarnessMemoryFrontMatter.strip(out)
        #expect(stripped.memoryId == "abc")
        #expect(stripped.body == vector3)
    }

    @Test("strip: no id line leaves the content unchanged and answers nil")
    func stripWithoutIdIsIdentity() {
        for content in [vector1, vector2, vector3, "", "---\n", "---\nmetadata:\n---\n"] {
            let stripped = HarnessMemoryFrontMatter.strip(content)
            #expect(stripped.memoryId == nil)
            #expect(stripped.body == content)
        }
    }

    @Test("strip: id value is trimmed; a metadata: line keeps its other children")
    func stripTrimsAndKeepsSiblings() {
        let content = "---\nmetadata:\n  moot_memory_id:   spaced  \n  type: user\n---\nbody\n"
        let stripped = HarnessMemoryFrontMatter.strip(content)
        #expect(stripped.memoryId == "spaced")
        #expect(stripped.body == "---\nmetadata:\n  type: user\n---\nbody\n")
    }

    @Test("inject / strip with a second key leaves an existing moot_memory_id line untouched")
    func secondKeyRoundTripKeepsMemoryId() {
        let withId = HarnessMemoryFrontMatter.inject(vector1, memoryId: "abc")
        let out = HarnessMemoryFrontMatter.inject(
            withId, key: HarnessMemoryFrontMatter.generatedIndexKey, value: "true")
        #expect(out == "---\nname: bob-viewport\ndescription: \"wide\"\nmetadata:\n  moot_generated_index: true\n  moot_memory_id: abc\n  node_type: memory\n  type: user\n  originSessionId: ca2fd6e7\n---\nbody\n")

        let marker = HarnessMemoryFrontMatter.strip(out, key: HarnessMemoryFrontMatter.generatedIndexKey)
        #expect(marker.value == "true")
        #expect(marker.body == withId, "stripping the second key is the byte inverse of injecting it")
        #expect(HarnessMemoryFrontMatter.strip(out).memoryId == "abc")
        #expect(HarnessMemoryFrontMatter.strip(marker.body).body == vector1)
        let absent = HarnessMemoryFrontMatter.strip(withId, key: HarnessMemoryFrontMatter.generatedIndexKey)
        #expect(absent.value == nil)
        #expect(absent.body == withId)
    }
}
