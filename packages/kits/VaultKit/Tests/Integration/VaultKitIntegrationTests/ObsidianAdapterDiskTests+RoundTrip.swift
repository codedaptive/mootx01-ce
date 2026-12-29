import Testing
import Foundation
@testable import VaultKit

extension ObsidianAdapterDiskTests {

    // MARK: - Round-trip tests

    @Test("toIR(fromIR(x)) == x for Obsidian-representable fields (default OKF mode)")
    func roundTripIsStableDefaultMode() throws {
        let source = makeTempVault()
        let dest = makeTempVault()
        defer {
            try? FileManager.default.removeItem(at: source)
            try? FileManager.default.removeItem(at: dest)
        }

        // Note body contains an explicit [[Link]] wikilink and a #topic tag —
        // both are parsed into NoteIR.links and NoteIR.tags by toIR.
        try write(
            """
            ---
            room: inbox
            udc: 004
            ---
            Body with a [[Link]] and a #topic tag.
            Second line.
            """,
            to: source.appendingPathComponent("Folder/Alpha.md")
        )
        try write(
            """
            ---
            room: archive
            ---
            Plain note, no links.
            """,
            to: source.appendingPathComponent("Beta.md")
        )

        let adapter = ObsidianAdapter()
        let first = try adapter.toIR(vaultURL: source)
        try adapter.fromIR(first, to: dest)
        let second = try adapter.toIR(vaultURL: dest)

        // Core fields must survive the round-trip.
        #expect(first.count == second.count)
        for (a, b) in zip(first.sorted { $0.stableSourceKey < $1.stableSourceKey },
                          second.sorted { $0.stableSourceKey < $1.stableSourceKey }) {
            #expect(a.stableSourceKey == b.stableSourceKey)
            #expect(a.originalPath == b.originalPath)
            #expect(a.tags == b.tags)
            // Links: target names must survive even if raw encoding changes
            // (wikilink → standard-md → back).
            let aTargets = Set(a.links.map(\.target))
            let bTargets = Set(b.links.map(\.target))
            #expect(aTargets == bTargets, "link targets must survive OKF round-trip")
        }
    }

    @Test("toIR(fromIR(x)) == x for Obsidian-representable fields (pureObsidianLinks=true)")
    func roundTripIsStablePureObsidianMode() throws {
        let source = makeTempVault()
        let dest = makeTempVault()
        defer {
            try? FileManager.default.removeItem(at: source)
            try? FileManager.default.removeItem(at: dest)
        }

        try write(
            """
            ---
            room: inbox
            udc: 004
            ---
            Body with a [[Link]] and a #topic tag.
            Second line.
            """,
            to: source.appendingPathComponent("Folder/Alpha.md")
        )
        try write(
            """
            ---
            room: archive
            ---
            Plain note, no links.
            """,
            to: source.appendingPathComponent("Beta.md")
        )

        let adapter = ObsidianAdapter(pureObsidianLinks: true)
        let first = try adapter.toIR(vaultURL: source)
        try adapter.fromIR(first, to: dest)
        let second = try adapter.toIR(vaultURL: dest)

        // Partial round-trip check: compares count, stable key, body, links, and
        // tags. Full value equality is not asserted — frontmatter fields (type:,
        // tags:) injected on write are excluded.
        #expect(first.count == second.count)
        for (a, b) in zip(first.sorted { $0.stableSourceKey < $1.stableSourceKey },
                          second.sorted { $0.stableSourceKey < $1.stableSourceKey }) {
            #expect(a.stableSourceKey == b.stableSourceKey)
            #expect(a.body == b.body)
            #expect(a.links == b.links)
            #expect(a.tags == b.tags)
        }
    }
}
