// BenchPathsTests/FDCWorkloadsTests.swift
//
// Pins the FDC workload order and code workload text.

import Testing
@testable import BenchPaths

@Suite("FDC workloads")
struct FDCWorkloadsTests {
    /// The Rust twin holds the same literal, pinning both ports to the same text.
    @Test func fdcCodeWorkloadMatchesAcrossPorts() throws {
        #expect(fdcWorkloads.map(\.name) == [
            "short_resolved", "medium_resolved", "long_mixed", "unresolved", "code",
        ])
        let code = fdcWorkloads.filter { $0.name == "code" }
        #expect(code.count == 1)
        let workload = try #require(code.first)
        #expect(workload.text == "fn hamming(a: u64, b: u64) -> u32 { (a ^ b).count_ones() }")
    }
}
