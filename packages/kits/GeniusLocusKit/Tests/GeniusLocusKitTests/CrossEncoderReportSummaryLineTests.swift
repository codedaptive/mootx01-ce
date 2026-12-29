// CrossEncoderReportSummaryLineTests.swift
//
// The CrossEncoderReport summaryLine format for applied and degraded reports.

import Foundation
import Testing
import LocusKit
import CorpusKit
import CorpusKitProviders
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// MARK: - summaryLine encoding

/// Pins the full `summaryLine` format for applied and degraded reports.
/// Mirrors Rust `summary_line_encodes_all_applied_fields` / `summary_line_encodes_degraded_report`.
/// Constructed with fixed values so the assertion is byte-identical regardless of run context.
@Suite("CrossEncoderReport summaryLine")
struct CrossEncoderReportSummaryLineTests {

    @Test("summaryLine encodes all applied fields in the shared format")
    func summaryLineEncodesAllAppliedFields() {
        let report = CrossEncoderReport(
            status: .applied,
            requested: true,
            reason: "explicit",
            profileID: "ms-marco-minilm-l6-cross-v1",
            modelVersion: "233902d25c440f23af6f7d6e94d2946bac0bee0a",
            backend: "fake",
            pool: 50,
            head: 30,
            spans: 3,
            scored: 30,
            coldLoad: true,
            stageMillis: 42)
        #expect(
            report.summaryLine ==
            "cross_encoder: applied profile=ms-marco-minilm-l6-cross-v1 reason=explicit backend=fake pool=50 head=30 scored=30 cold_load ms=42"
        )
    }

    @Test("summaryLine encodes a degraded report without the applied-only fields")
    func summaryLineEncodesDegradedReport() {
        let report = CrossEncoderReport(
            status: .degraded,
            requested: true,
            reason: CrossEncoderStage.Reason.modelUnavailable,
            profileID: "ms-marco-minilm-l6-cross-v1",
            modelVersion: nil,
            backend: nil,
            pool: 0,
            head: 0,
            spans: 0,
            scored: 0,
            coldLoad: false,
            stageMillis: nil)
        #expect(
            report.summaryLine ==
            "cross_encoder: degraded profile=ms-marco-minilm-l6-cross-v1 reason=model_unavailable"
        )
    }
}
