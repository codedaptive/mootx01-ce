// Tests/Integration/BenchFailureTests/FailureParityTests+FDCBench.swift
//
// fdc-bench runs: an unwritable `--out` exits 1, the child reconciles only the
// sandbox lattice table, and the report names exactly the shared workloads.

import BenchPaths
import Foundation
import Testing

extension FailureParityTests {

    /// FDC artifacts ship with the build as LatticeLib Bundle.module resources beside
    /// the executable. Artifacts unavailable means a broken build, never a skip.
    @Test func fdcBenchUnwritableOutExitsOne() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        try box.makeFile("blocker")
        let target = box.path("blocker/f.json")
        let run = try await runBench(
            Bench.fdc, ["--quick", "--out", target], logs: box.logs,
            environment: ["LATTICE_POOL_DIR": box.path("lattice/pool")])
        expectExit(run, 1)
        let prefix = "fdc-bench: cannot write \(target): "
        #expect(run.stderr.components(separatedBy: .newlines).contains { line in
            line.hasPrefix(prefix) &&
                !line.dropFirst(prefix.count).trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
        }, "missing write error with reason; stderr: \(run.stderr)")
        #expect(!run.stderr.contains("FDC artifacts unavailable"), "stderr: \(run.stderr)")
    }

    /// Checks that the fdc child reconciles the sandbox table: the planted stale table is
    /// quarantined and replaced. Without the pool override the child reads the user's
    /// pool, the sandbox table stays stale, and this fails.
    @Test func fdcBenchReconcilesOnlyTheScratchLatticeTable() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let bundled = repositoryRoot().appendingPathComponent(
            "packages/libs/LatticeLib/Sources/LatticeLib/Resources/WordClassTable.json")
        let data = try Data(contentsOf: bundled)
        var table = try #require(JSONSerialization.jsonObject(with: data) as? [String: Any])
        table["table_version"] = "0.0.0-stale"
        let stale = try JSONSerialization.data(withJSONObject: table)
        try box.makeFile("lattice/WordClassTable.json", contents: try #require(String(data: stale, encoding: .utf8)))

        let run = try await runBench(
            Bench.fdc, ["--quick", "--out", box.path("f.json")], logs: box.logs,
            environment: ["LATTICE_POOL_DIR": box.path("lattice/pool")])
        expectExit(run, 0)

        let quarantine = URL(fileURLWithPath: box.path("lattice/pool/quarantine"), isDirectory: true)
        let files = (try? FileManager.default.contentsOfDirectory(at: quarantine, includingPropertiesForKeys: nil)) ?? []
        let hasStaleTable = files.contains { file in
            guard let data = try? Data(contentsOf: file),
                  let object = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else { return false }
            return object["table_version"] as? String == "0.0.0-stale"
        }
        #expect(hasStaleTable, "quarantine did not contain the stale table")
        let currentData = try Data(contentsOf: URL(fileURLWithPath: box.path("lattice/WordClassTable.json")))
        let current = try #require(JSONSerialization.jsonObject(with: currentData) as? [String: Any])
        let version = try #require(current["table_version"] as? String)
        #expect(version != "0.0.0-stale", "sandbox table was not reconciled")
    }

    @Test func fdcBenchReportNamesExactlyTheSharedWorkloads() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let out = box.path("f.json")
        let run = try await runBench(
            Bench.fdc, ["--quick", "--out", out], logs: box.logs,
            environment: ["LATTICE_POOL_DIR": box.path("lattice/pool")])
        expectExit(run, 0)
        expectWritten(out)
        let data = try Data(contentsOf: URL(fileURLWithPath: out))
        let report = try #require(JSONSerialization.jsonObject(with: data) as? [String: Any])
        let rows = try #require(report["measurements"] as? [[String: Any]])
        #expect(!rows.isEmpty)
        var names: [String] = []
        for row in rows {
            let name = try #require(row["workload"] as? String)
            let bytes = try #require(row["bytes"] as? Int)
            if names.last != name { names.append(name) }
            let workload = try #require(fdcWorkloads.first { $0.name == name })
            #expect(bytes == workload.text.utf8.count, "incorrect bytes for \(name)")
        }
        #expect(names == fdcWorkloads.map(\.name))
    }
}
