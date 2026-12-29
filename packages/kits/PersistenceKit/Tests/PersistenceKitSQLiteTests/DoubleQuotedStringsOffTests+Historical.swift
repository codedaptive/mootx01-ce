// DoubleQuotedStringsOffTests+Historical.swift
// DoubleQuotedStringsOffTests: the S-152 premise and the shared historical fixture checksums.

import Testing
import Foundation
import CryptoKit
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteConfig
@testable import PersistenceKitSQLite
import SQLCipher

extension DoubleQuotedStringsOffTests {

    // MARK: - S-152 premise and the shared historical fixtures (pk-historical-fixtures-shared)
    //
    // A historical index is written with DQS on, outside the product (S-152). Swift cannot turn DQS on: the C
    // facade only disables and reads it. So the Swift premise runs on a scratch copy of the checked-in file that
    // the Rust generator built with DQS on from Tests/Conformance/historical_flat_fixtures.sql. Both ports link the
    // same SQLCipher amalgamation (packages/libs/SQLCipher); the engine line the probe prints shows which one ran.

    /// S-152 premise, Swift engine: the old shape, with the real chronological index built before the split columns existed.
    @Test func s152OldShapeChronoIndexReopensDQSOffOnTheLinkedEngine() throws {
        try Self.s152RoutedReopen(variant: "OLD_SHAPE", expectedRows: 2, mismatchBeforeReindex: false)
    }

    /// S-152 premise, Swift engine: the stale-completed index, built before the split columns and completed after them.
    @Test func s152StaleCompletedChronoIndexReopensDQSOffOnTheLinkedEngine() throws {
        try Self.s152RoutedReopen(variant: "STALE_CHRONO", expectedRows: 2, mismatchBeforeReindex: true)
    }

    /// Every checked-in fixture and the SQL source hash to the values `historical_fixtures.sha256` records, so the
    /// Swift port reads the same bytes the Rust generator wrote. The checksum file is `shasum -a 256` output.
    @Test func historicalFixtureBytesMatchTheRecordedChecksums() throws {
        let listing = try String(
            contentsOf: Self.conformanceDirectory.appendingPathComponent("historical_fixtures.sha256"),
            encoding: .utf8)
        var recorded: [String: String] = [:]
        for line in listing.split(separator: "\n") {
            let fields = line.split(separator: " ", omittingEmptySubsequences: true)
            guard fields.count == 2, let name = fields[1].split(separator: "/").last else { continue }
            recorded[String(name)] = String(fields[0])
        }
        var names = Self.historicalVariants.map { "historical_\($0.lowercased()).flat.sqlite" }
        names.append("historical_flat_fixtures.sql")
        #expect(recorded.count == names.count, "the checksum file must list the \(names.count) checked-in files; it lists \(recorded.count)")
        for name in names {
            let data = try Data(contentsOf: Self.conformanceDirectory.appendingPathComponent(name))
            let digest = SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
            #expect(digest == recorded[name], "\(name) must match its recorded SHA-256")
        }
    }
}
