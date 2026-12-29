// IntellectusTests.swift
//
// §1 Gating: disabled → payload never evaluated. The suite drives the
// process-global `Intellectus`, so it is nested in the `.serialized` parent
// `ProcessGlobalIntellectusTests`, declared in IntellectusLibTests.swift.

import Foundation
import Testing
@testable import IntellectusLib

extension ProcessGlobalIntellectusTests {

// MARK: - §1 Gating: disabled → closure never evaluated

@Suite("§1 Gating — disabled path")
struct DisabledGatingTests {

    @Test("side-effect counter stays zero after many disabled reports")
    func sideEffectCounterStaysZeroAfterManyDisabledReports() {
        let holder = _IntellectusHolder()
        var callCount = 0

        for _ in 0..<1000 {
            holder.report({
                callCount += 1
                return StatSample.metric(
                    name: "test.bulk",
                    value: Double(callCount),
                    tags: [:],
                    ts: 0.0
                )
            }())
        }
        #expect(callCount == 0,
            "1000 disabled reports must never invoke the closure")
    }

    @Test("public Intellectus.report does not evaluate closure when disabled")
    func publicAPIDoesNotEvaluateClosureWhenDisabled() {
        // Ensure disabled before test; install a counting sink to detect
        // any accidental call-through.
        let sink = CountingSink()
        Intellectus.install(sink: sink)
        Intellectus.setEnabled(false)

        var closureHits = 0
        Intellectus.report({
            closureHits += 1
            return StatSample.metric(
                name: "test.public.disabled",
                value: 1.0,
                tags: [:],
                ts: 0.0
            )
        }())

        #expect(closureHits == 0)
        #expect(sink.count == 0)

        // Restore defaults so later tests are not polluted.
        Intellectus.install(sink: NoOpSink.shared)
        Intellectus.setEnabled(false)
    }
}
}
