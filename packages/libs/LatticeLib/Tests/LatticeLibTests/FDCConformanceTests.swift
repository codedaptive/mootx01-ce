// FDCConformanceTests.swift
//
// Swift half of the shared Swift/Rust deterministic HMM conformance gate.
// allConformanceVectorsMatch checks code from FDC.encode(_:taggerChoice: .hmm)
// and code/Q-ID from FDC.encodeAnchor(_:recordNovel: false), plus FDC.ancestors
// and FDC.label results, against every shared fixture vector.

import Foundation
import Testing
@testable import LatticeLib

private struct ConformanceVector: Codable {
    let input: String
    let code: String?
    let conceptQID: String?
    let ancestors: [String]
    let label: String?

    enum CodingKeys: String, CodingKey {
        case input, code, ancestors, label
        case conceptQID = "concept_qid"
    }
}

// Kept tests block on the one-time FDC build in FDCRuntime.swift (FDC.bundle).
// Serializing this suite caps the shared test threads it can hold to one.
@Suite("FDC Swift/Rust conformance vectors", .serialized)
struct FDCConformanceTests {
    init() throws {
        try LatticeTestEnvironment.prepare()
    }

    private func fixtureURL(sourceFile: String = #filePath) -> URL {
        URL(fileURLWithPath: sourceFile)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("rust/tests/fixtures/fdc_conformance.json")
    }

    private func loadVectors() throws -> [ConformanceVector] {
        let url = fixtureURL()
        let data = try #require(
            try? Data(contentsOf: url),
            "fdc_conformance.json must be readable at \(url.path)")
        return try JSONDecoder().decode([ConformanceVector].self, from: data)
    }

    @Test("all HMM conformance vectors match")
    func allConformanceVectorsMatch() throws {
        // slow: end-to-end product validation (FDC build)
        let vectors = try loadVectors()
        #expect(!vectors.isEmpty)
        var failures: [String] = []
        for vector in vectors {
            let code = FDC.encode(vector.input, taggerChoice: .hmm)
            let anchor = FDC.encodeAnchor(vector.input, recordNovel: false)
            let ancestors = anchor.code.map { FDC.ancestors(of: $0) } ?? []
            let label = anchor.code.flatMap { FDC.label(for: $0) }
            if code != vector.code {
                failures.append(
                    "MISMATCH field=code(encode .hmm) input=\(vector.input.debugDescription) " +
                    "expected=\(String(describing: vector.code)) got=\(String(describing: code))")
            }
            if anchor.code != vector.code {
                failures.append(
                    "MISMATCH field=code input=\(vector.input.debugDescription) " +
                    "expected=\(String(describing: vector.code)) got=\(String(describing: anchor.code))")
            }
            if anchor.conceptQID != vector.conceptQID {
                failures.append(
                    "MISMATCH field=concept_qid input=\(vector.input.debugDescription) " +
                    "expected=\(String(describing: vector.conceptQID)) got=\(String(describing: anchor.conceptQID))")
            }
            if ancestors != vector.ancestors {
                failures.append(
                    "MISMATCH field=ancestors input=\(vector.input.debugDescription) " +
                    "expected=\(vector.ancestors) got=\(ancestors)")
            }
            if label != vector.label {
                failures.append(
                    "MISMATCH field=label input=\(vector.input.debugDescription) " +
                    "expected=\(String(describing: vector.label)) got=\(String(describing: label))")
            }
        }
        #expect(
            failures.isEmpty,
            "FDC HMM conformance FAILED:\n\(failures.joined(separator: "\n"))")
    }

    @Test("FDC ancestors façade, direct")
    func fdcAncestorsFacadeDirect() {
        // slow: end-to-end product validation (FDC build)
        // Ancestry follows the code shape, including codes absent from the frame.
        let cases: [(code: String, expected: [String])] = [
            ("547.7", ["000", "500", "540", "547"]),
            ("006.6", ["000", "006"]),
            ("000", []),
            ("", []),
            ("UNRESOLVED", []),
            ("999", ["000", "900", "990"]),
        ]
        for (code, expected) in cases {
            #expect(FDC.ancestors(of: code) == expected, "ancestors for \(code.debugDescription)")
        }
    }

    @Test("regenerate conformance fixture (REGEN_FDC_FIXTURE=1 only)")
    func regenerateConformanceFixture() throws {
        // Only REGEN_FDC_FIXTURE=1 enables this slow fixture rewrite, which re-encodes
        // every fixture vector with the bundled encoder.
        guard ProcessInfo.processInfo.environment["REGEN_FDC_FIXTURE"] == "1" else {
            return
        }
        // Read only inputs so the generator can also upgrade an input/code-only fixture.
        struct FixtureInput: Decodable {
            let input: String
        }
        let data = try Data(contentsOf: fixtureURL())
        let inputs = try JSONDecoder().decode([FixtureInput].self, from: data)
        let updated = inputs.map { vector in
            let anchor = FDC.encodeAnchor(vector.input, recordNovel: false)
            return ConformanceVector(
                input: vector.input,
                code: anchor.code,
                conceptQID: anchor.conceptQID,
                ancestors: anchor.code.map { FDC.ancestors(of: $0) } ?? [],
                label: anchor.code.flatMap { FDC.label(for: $0) })
        }
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        try encoder.encode(updated).write(to: fixtureURL(), options: .atomic)
        let general = updated.filter { $0.code == "000" }.count
        print("Regenerated \(fixtureURL().path): \(updated.count) vectors, \(general) general")
    }
}
