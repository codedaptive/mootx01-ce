// LearnedReferenceTests+BitmapAxes.swift
// LearnedReferenceTests: the §2.4 operational bitmap axes (refresh_policy, drift_severity, mode, source) and their composite.

import Foundation
import Testing
@testable import LocusKit

extension LearnedReferenceTests {
    // MARK: - §2.4 refresh_policy (bits 0–5, scale-gapped)

    @Test("RefreshPolicy raw values match cookbook §2.4 (scale-gapped)")
    func refreshPolicyRawValues() {
        #expect(RefreshPolicy.none.rawValue == 0)
        #expect(RefreshPolicy.monthly.rawValue == 16)
        #expect(RefreshPolicy.weekly.rawValue == 24)
        #expect(RefreshPolicy.daily.rawValue == 32)
        #expect(RefreshPolicy.onDemand.rawValue == 48)
        #expect(RefreshPolicy.realtime.rawValue == 56)
    }

    @Test("refreshPolicy decodes bits 0–5; scale-gap sentinels fall back to .none")
    func refreshPolicyField() {
        for p in [RefreshPolicy.none, .monthly, .weekly, .daily, .onDemand, .realtime] {
            #expect(sampleReference(operationalBitmap: Int64(p.rawValue)).refreshPolicy == p)
        }
        for raw in [1, 8, 15, 17, 23, 33, 47, 49, 55, 57, 63] {
            #expect(sampleReference(operationalBitmap: Int64(raw)).refreshPolicy == .none)
        }
    }

    @Test("RefreshPolicy Comparable orders by raw value")
    func refreshPolicyComparable() {
        #expect(RefreshPolicy.none < .monthly)
        #expect(RefreshPolicy.monthly < .weekly)
        #expect(RefreshPolicy.weekly < .daily)
        #expect(RefreshPolicy.daily < .onDemand)
        #expect(RefreshPolicy.onDemand < .realtime)
    }

    // MARK: - §2.4 drift_severity (bits 6–11, scale-gapped)

    @Test("DriftSeverity raw values match cookbook §2.4 (scale-gapped)")
    func driftSeverityRawValues() {
        #expect(DriftSeverity.none.rawValue == 0)
        #expect(DriftSeverity.minor.rawValue == 16)
        #expect(DriftSeverity.major.rawValue == 32)
        #expect(DriftSeverity.critical.rawValue == 48)
    }

    @Test("driftSeverity decodes bits 6–11; sentinels fall back to .none")
    func driftSeverityField() {
        for s in [DriftSeverity.none, .minor, .major, .critical] {
            #expect(sampleReference(operationalBitmap: Int64(s.rawValue) << 6).driftSeverity == s)
        }
        for raw in [1, 8, 15, 17, 31, 33, 47, 49, 63] {
            #expect(sampleReference(operationalBitmap: Int64(raw) << 6).driftSeverity == .none)
        }
    }

    @Test("DriftSeverity Comparable orders by raw value")
    func driftSeverityComparable() {
        #expect(DriftSeverity.none < .minor)
        #expect(DriftSeverity.minor < .major)
        #expect(DriftSeverity.major < .critical)
    }

    // MARK: - §2.4 mode (bit 12)

    @Test("mode decodes bit 12; clear = byReference, set = byIngestion")
    func modeField() {
        #expect(LearnMode.byReference.rawValue == 0)
        #expect(LearnMode.byIngestion.rawValue == 1)
        #expect(sampleReference(operationalBitmap: 0).mode == .byReference)
        #expect(sampleReference(operationalBitmap: Int64(1) << 12).mode == .byIngestion)
    }

    // MARK: - §2.4 source (bits 13–18, contiguous)

    @Test("acquisitionSource decodes bits 13–18; reserved raws fall back to .user")
    func acquisitionSourceField() {
        let cases: [LearnedReferenceSource] = [
            .user, .federation, .householdPairing, .fleetPairing, .tierInheritance, .pairedEstate
        ]
        for src in cases {
            #expect(sampleReference(operationalBitmap: Int64(src.rawValue) << 13).acquisitionSource == src)
        }
        for raw in [6, 7, 15, 31, 63] {
            #expect(sampleReference(operationalBitmap: Int64(raw) << 13).acquisitionSource == .user)
        }
    }

    // MARK: - Composite operational round-trip (all four axes at once)

    /// refresh=weekly(24) | drift=major(32)<<6 | mode=byIngestion(1)<<12
    /// | source=federation(1)<<13. Each axis must decode independently with
    /// no bleed across the field boundaries.
    @Test("composite operational bitmap round-trips through all four §2.4 axes")
    func compositeOperational() {
        let raw: Int64 =
            Int64(RefreshPolicy.weekly.rawValue)
            | (Int64(DriftSeverity.major.rawValue) << 6)
            | (Int64(1) << 12)
            | (Int64(LearnedReferenceSource.federation.rawValue) << 13)
        let r = sampleReference(operationalBitmap: raw)
        #expect(r.refreshPolicy == .weekly)
        #expect(r.driftSeverity == .major)
        #expect(r.mode == .byIngestion)
        #expect(r.acquisitionSource == .federation)
    }
}
