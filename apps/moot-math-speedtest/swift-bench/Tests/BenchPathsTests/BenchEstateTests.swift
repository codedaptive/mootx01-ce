// BenchPathsTests/BenchEstateTests.swift
//
// Pins the estate tag every ml-bench algorithm call carries.

import Foundation
import Testing
@testable import BenchPaths

@Suite("Bench estate tag")
struct BenchEstateTests {

    /// The label is "bench". It is only a label: telemetry stays off because
    /// Intellectus is disabled by default, so the tag does not route anywhere.
    @Test("benchEstate is the bench label")
    func benchEstateIsTheBenchLabel() {
        #expect(benchEstate == "bench")
    }

}
