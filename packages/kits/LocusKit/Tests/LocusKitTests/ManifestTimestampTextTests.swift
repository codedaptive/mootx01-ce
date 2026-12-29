// ManifestTimestampTextTests.swift
//
// LocusKit reads and writes text timestamps through PersistenceKit's `ISO8601`
// (PERSISTENCEKIT_SPEC I-3, LOCUSKIT_SPEC I-7): one writer and one parser,
// proleptic Gregorian for years 0001-9999. The manifest keeps created_at and
// last_modified as plain text, so `readManifest` is the reader under test. Every
// instant of PersistenceKit/Tests/Conformance/timestamp_text_edges.tsv must read
// back to its millisecond, including pre-1582-10-15 dates that a Foundation
// `ISO8601DateFormatter` reads as Julian (days off).

import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

@Suite("LocusKit manifest timestamps: the PersistenceKit reader and writer", .scratchDirectory)
struct ManifestTimestampTextTests {

    private struct Row { let millis: Int64; let text: String; let label: String }

    private func fixtureRows() throws -> [Row] {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../../../PersistenceKit/Tests/Conformance/timestamp_text_edges.tsv")
            .standardizedFileURL
        let text = try String(contentsOf: url, encoding: .utf8)
        return try text.split(whereSeparator: \.isNewline).compactMap { line in
            guard !line.hasPrefix("#") else { return nil }
            let f = line.split(separator: "\t").map(String.init)
            return Row(millis: try #require(Int64(f[0])), text: f[1], label: f[2])
        }
    }

    @Test func manifestDatesReadEveryFixtureInstant() async throws {
        let (store, url) = try await TestStorage.makeStore()
        // Every row, the reader-only ones (fourth column `read`, digits past the
        // millisecond) included: the manifest reads stored text, floored to
        // the millisecond (PERSISTENCEKIT_SPEC I-3).
        let rows = try fixtureRows()
        #expect(rows.count == 22)
        for row in rows {
            try await store.setMeta(key: ManifestKey.createdAt.rawValue, value: row.text)
            let manifest = try await store.readManifest()
            #expect(ISO8601.epochMilliseconds(from: manifest.createdAt) == row.millis, "\(row.label)")
        }
    }

    @Test func manifestDatesAcceptTheWholeSecondShape() async throws {
        let (store, url) = try await TestStorage.makeStore()
        try await store.setMeta(key: ManifestKey.lastModified.rawValue, value: "2026-06-12T18:02:48Z")
        let manifest = try await store.readManifest()
        #expect(ISO8601.string(from: manifest.lastModified) == "2026-06-12T18:02:48.000Z")
    }

    @Test func manifestWriterIsTheCanonicalText() async throws {
        let (store, url) = try await TestStorage.makeStore()
        let created = try #require(try await store.getMeta(key: ManifestKey.createdAt.rawValue))
        // The canonical shape the PersistenceKit writer prints, and it reads back unchanged.
        #expect(created.utf8.count == 24)
        #expect(created.hasSuffix("Z"))
        let parsed = try #require(ISO8601.date(from: created))
        #expect(ISO8601.string(from: parsed) == created)
    }
}
