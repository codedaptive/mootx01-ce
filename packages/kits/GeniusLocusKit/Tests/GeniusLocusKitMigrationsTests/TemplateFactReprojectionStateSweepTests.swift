// TemplateFactReprojectionStateSweepTests.swift
//
// G5 of spotlight-parse-defects-2: the template re-projection pass rewrites a fact's
// triple and clears operational bit 14 (factVectorsIndexed) only when the fact is
// active. Active means its state is in the declared Cluster A set {0,1,2,3}. A
// retired fact keeps bit 14, because its vector rows still await the retired-fact
// sweep. The pass is swept over every state raw 0..<64 on one estate, through the
// public `TemplateFactReprojection.run`.
//
// Each fact is a v3 "decision" payload whose re-projected subject differs from the
// stored one, so the triple always changes and bit 14 is the only observable of
// the state gate.

import FactExtractionKit
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing

@Suite("G5 template fact re-projection state liveness", .serialized)
struct TemplateFactReprojectionStateSweepTests {
    let now = Date(timeIntervalSince1970: 1_790_200_000)
    let owner = OwnerCredentials(ownerIdentifier: "template-reprojection-state-sweep")

    /// Precondition: every raw's triple is re-projected, so bit 14 is a fair
    /// observable of the state gate. A failure here is a fixture or pass problem,
    /// not a state-liveness result.
    @Test("G5 precondition: every raw's triple is re-projected")
    func everyRawIsReprojected() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let storage = try await estate(directory.appendingPathComponent("estate.sqlite"))
        let library = try TemplateFactReprojectionTests.library()

        let report = try await TemplateFactReprojection.run(storage: storage, library: library)
        #expect(report.examined == 64, "examined \(report.examined) of 64 raws")

        var reprojected = Set<Int>()
        for raw in 0..<64 {
            let subject = try await row(storage, raw: raw)["subject"]
            if case .text(let text)? = subject, text == "Decider \(raw)" {
                reprojected.insert(raw)
            }
        }
        let all = Set(0..<64)
        #expect(reprojected == all,
                "not re-projected: \(all.subtracting(reprojected).sorted())")
    }

    /// Bit 14 is cleared for exactly the Cluster A raws. Every other raw keeps
    /// it: superseded (16), decayed, withdrawn, expired, rejected, tombstoned,
    /// and undeclared raws alike.
    @Test("G5: bit 14 is cleared for exactly cluster A across 0..<64")
    func vectorBitClearedForExactlyClusterA() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let storage = try await estate(directory.appendingPathComponent("estate.sqlite"))
        let library = try TemplateFactReprojectionTests.library()

        _ = try await TemplateFactReprojection.run(storage: storage, library: library)

        var cleared = Set<Int>()
        for raw in 0..<64 {
            let bitmap = int64(try await row(storage, raw: raw)["operationalBitmap"]) ?? 0
            if bitmap & KGFact.factVectorsIndexedFlag == 0 {
                cleared.insert(raw)
            }
        }
        #expect(cleared == Self.activeRaws,
                "observed-only \(cleared.subtracting(Self.activeRaws).sorted()), missing \(Self.activeRaws.subtracting(cleared).sorted())")
    }
}
