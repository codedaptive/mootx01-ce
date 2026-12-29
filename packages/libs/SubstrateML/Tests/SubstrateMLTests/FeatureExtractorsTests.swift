// FeatureExtractorsTests.swift
//
// Per-stream ambient feature extractors per cookbook § 3.9.
// swift-testing peer suite for Sources/SubstrateML/FeatureExtractors.swift.
//
// Coverage: HealthKit determinism, stream-source flag and UDC lattice
// anchor for HealthKit + CoreLocation, rowId/HLC passthrough (HealthKit),
// input-sensitivity (HealthKit), EventKit attendee-order independence,
// CoreLocation geohash bucketing, and the narrowing table
// (Tests/SharedVectors/ambient_narrowing.tsv): every scaled feature value,
// including NaN, infinities and out-of-range values, lands in the subhash
// exactly as Rust's `as` cast puts it, across all five extractors.
// Fingerprints are computed under a fixed, deterministically generated
// hyperplane family.

import Foundation
import Testing
import SubstrateTypes
@testable import SubstrateML

@Suite("FeatureExtractors")
struct FeatureExtractorsTests {

    // A fixed, deterministically generated four-block family so the
    // SimHash projections are reproducible across runs. The ambient
    // feature extractors feed a single 64-bit subhash word to every
    // block (SimHash.fingerprint(fromSubhashes:)), so each block here
    // is a 64-bit-input family — distinct from the 192/64/64/64
    // estate-local row family.
    private let family: [HyperplaneFamily] = {
        let seed = [UInt8](repeating: 0x5A, count: 32)
        return (0..<4).map {
            HyperplaneFamily.generate(seed: seed, blockIndex: $0, inputBitLength: 64)
        }
    }()

    private func hlc(_ t: Int64) -> HLC { HLC(physicalTime: t, logicalCount: 0, nodeID: 1) }

    private func healthSample(value: Double = 1234) -> HealthKitSample {
        HealthKitSample(quantityType: "stepCount", value: value, unit: "count",
                        startDate: 1000, endDate: 2000, sourceDevice: "Watch")
    }

    @Test("the HealthKit extractor is deterministic on its inputs")
    func healthKitDeterministic() {
        let ex = HealthKitExtractor(hyperplanes: family)
        let id = UUID()
        let a = ex.extract(healthSample(), hlc: hlc(100), rowId: id)
        let b = ex.extract(healthSample(), hlc: hlc(100), rowId: id)
        #expect(a.fingerprint == b.fingerprint)
        #expect(a.payload == b.payload)
    }

    @Test("each extractor tags its own stream-source flag and UDC anchor")
    func streamSourceAndLattice() {
        let id = UUID()
        let health = HealthKitExtractor(hyperplanes: family).extract(healthSample(), hlc: hlc(1), rowId: id)
        #expect(health.streamSource == StreamSourceFlag.healthkit.rawValue)
        #expect(health.lattice == LatticeAnchor.udc("613.71"))

        let loc = CoreLocationExtractor(hyperplanes: family).extract(
            CoreLocationSample(latitude: 37.33, longitude: -122.03, altitude: 10,
                               speed: 1, course: 90, timestamp: 1, horizontalAccuracy: 5),
            hlc: hlc(1), rowId: id)
        #expect(loc.streamSource == StreamSourceFlag.corelocation.rawValue)
        #expect(loc.lattice == LatticeAnchor.udc("914"))
        #expect(loc.payload.isEmpty)   // CoreLocation carries no payload
    }

    @Test("the rowId and capture HLC pass through unchanged")
    func passesThroughIdentity() {
        let id = UUID()
        let row = HealthKitExtractor(hyperplanes: family).extract(healthSample(), hlc: hlc(777), rowId: id)
        #expect(row.rowId == id)
        #expect(row.captureHLC == hlc(777))
    }

    @Test("materially different samples produce different fingerprints")
    func sensitivity() {
        let ex = HealthKitExtractor(hyperplanes: family)
        let id = UUID()
        let a = ex.extract(healthSample(value: 100), hlc: hlc(1), rowId: id)
        let b = ex.extract(healthSample(value: 999_999), hlc: hlc(1), rowId: id)
        #expect(a.fingerprint != b.fingerprint)
    }

    @Test("EventKit attendee hashing is order-independent")
    func eventKitAttendeeOrderIndependent() {
        let ex = EventKitExtractor(hyperplanes: family)
        let id = UUID()
        func sample(_ attendees: [String]) -> EventKitSample {
            EventKitSample(eventIdentifier: "E1", title: "Standup",
                           startDate: 1000, endDate: 2000, calendarIdentifier: "work",
                           attendees: attendees, location: "Room 1")
        }
        let ab = ex.extract(sample(["alice", "bob"]), hlc: hlc(1), rowId: id)
        let ba = ex.extract(sample(["bob", "alice"]), hlc: hlc(1), rowId: id)
        #expect(ab.fingerprint == ba.fingerprint)
    }

    @Test("geohash quantization is deterministic and precision-bucketed")
    func geohashQuantization() {
        let g1 = CoreLocationExtractor.quantizeGeohash(lat: 37.331, lon: -122.031, precision: 2)
        let g2 = CoreLocationExtractor.quantizeGeohash(lat: 37.331, lon: -122.031, precision: 2)
        #expect(g1 == g2)
        // precision 2 ⇒ buckets at 0.01; 37.331 → floor(3733.1) = 3733.
        #expect(g1 == "3733,-12204")
    }

    // MARK: - Narrowing table

    private struct NarrowingRow {
        let field: String
        let input: String
        let narrowed: String
        let aux: String
        let label: String
    }

    private func narrowingRows() throws -> [NarrowingRow] {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("SharedVectors/ambient_narrowing.tsv")
        let text = try String(contentsOf: url, encoding: .utf8)
        return text.split(whereSeparator: \.isNewline).compactMap { line in
            guard !line.hasPrefix("#") else { return nil }
            let f = line.split(separator: "|", omittingEmptySubsequences: false).map(String.init)
            return NarrowingRow(field: f[0], input: f[1], narrowed: f[2], aux: f[3], label: f[4])
        }
    }

    /// The four subhash words a sample is expected to produce, built by hand
    /// from the table's narrowed value, then projected through the same
    /// family. The extractor's fingerprint must equal it.
    private func expectedFingerprint(_ words: [UInt64]) -> Fingerprint256 {
        SimHash.fingerprint(fromSubhashes: words, hyperplanes: family)
    }

    private static let prime: UInt64 = 0x100000001B3

    @Test("every feature value narrows into its subhash as Rust's `as` cast does (shared table)")
    func narrowingMatchesSharedTable() throws {
        let rows = try narrowingRows()
        let id = UUID()
        var seen: [String: Int] = [:]
        for row in rows {
            seen[row.field, default: 0] += 1
            let note = "\(row.field) \(row.label)"
            switch row.field {
            case "healthkit.endDate", "healthkit.value":
                let x = try #require(Double(row.input), Comment(rawValue: note))
                let n = UInt64(bitPattern: try #require(Int64(row.narrowed), Comment(rawValue: note)))
                let isEnd = row.field == "healthkit.endDate"
                let sample = HealthKitSample(quantityType: "stepCount", value: isEnd ? 1234 : x, unit: "count",
                                             startDate: 1000, endDate: isEnd ? x : 2000, sourceDevice: "Watch")
                let got = HealthKitExtractor(hyperplanes: family).extract(sample, hlc: hlc(1), rowId: id)
                let words: [UInt64] = [FNV.hash64("stepCount"),
                             isEnd ? 1_234_000_000 : n,
                             isEnd ? n : 2_000_000,
                             FNV.hash64("Watch")]
                #expect(got.fingerprint == expectedFingerprint(words), Comment(rawValue: note))
            case "eventkit.startDate":
                let x = try #require(Double(row.input), Comment(rawValue: note))
                let n = UInt64(bitPattern: try #require(Int64(row.narrowed), Comment(rawValue: note)))
                let sample = EventKitSample(eventIdentifier: "E1", title: "Standup", startDate: x, endDate: 2000,
                                            calendarIdentifier: "work", attendees: ["bob", "alice"],
                                            location: "Room 1")
                let got = EventKitExtractor(hyperplanes: family).extract(sample, hlc: hlc(1), rowId: id)
                var att: UInt64 = 0xCBF29CE484222325
                for a in ["alice", "bob"] { att = (att ^ FNV.hash64(a)) &* Self.prime }
                let words: [UInt64] = [FNV.hash64("Standup"), n, FNV.hash64("work"), att]
                #expect(got.fingerprint == expectedFingerprint(words), Comment(rawValue: note))
            case "corelocation.latitude", "corelocation.altitude":
                let x = try #require(Double(row.input), Comment(rawValue: note))
                let n = try #require(Int64(row.narrowed), Comment(rawValue: note))
                let isLat = row.field == "corelocation.latitude"
                let lat = isLat ? x : 37.33
                let sample = CoreLocationSample(latitude: lat, longitude: -122.03, altitude: isLat ? 10 : x,
                                                speed: 1, course: 90, timestamp: 1, horizontalAccuracy: 5)
                let got = CoreLocationExtractor(hyperplanes: family).extract(sample, hlc: hlc(1), rowId: id)
                // Finite defaults narrow without saturating, so plain casts are exact here.
                let latQ = isLat ? n : Int64(37.33 * 1_000_000)
                let lonQ = Int64(-122.03 * 1_000_000)
                let auxBucket = isLat ? Int64(row.aux) : Int64((37.33 * 1_000_000).rounded(.down))
                let latBucket = try #require(auxBucket, Comment(rawValue: note))
                let lonBucket = Int64((-122.03 * 1_000_000).rounded(.down))
                let geohash = "\(latBucket),\(lonBucket)"
                #expect(CoreLocationExtractor.quantizeGeohash(lat: lat, lon: -122.03, precision: 6) == geohash,
                        Comment(rawValue: note))
                let words: [UInt64] = [UInt64(bitPattern: latQ) &* Self.prime,
                             UInt64(bitPattern: lonQ) &* Self.prime,
                             UInt64(bitPattern: isLat ? 10 : n),
                             FNV.hash64(geohash)]
                #expect(got.fingerprint == expectedFingerprint(words), Comment(rawValue: note))
            case "systemtelemetry.cpuPercent", "systemtelemetry.batteryLevel", "systemtelemetry.thermalState":
                let n = try #require(UInt64(row.narrowed), Comment(rawValue: note))
                var cpu: Float = 12.5, battery: Float = 0.5, thermal = 1
                switch row.field {
                case "systemtelemetry.cpuPercent": cpu = try #require(Float(row.input), Comment(rawValue: note))
                case "systemtelemetry.batteryLevel": battery = try #require(Float(row.input), Comment(rawValue: note))
                default: thermal = try #require(Int(row.input), Comment(rawValue: note))
                }
                let sample = SystemTelemetrySample(cpuPercent: cpu, memoryUsedBytes: 7, diskFreeBytes: 8,
                                                   networkUpBytes: 3, networkDownBytes: 4, batteryLevel: battery,
                                                   thermalState: thermal, captureTime: 1)
                let got = SystemTelemetryExtractor(hyperplanes: family).extract(sample, hlc: hlc(1), rowId: id)
                // Defaults: 12.5 * 100 = 1250, 0.5 * 1000 = 500, thermal 1.
                let cpuWord = row.field == "systemtelemetry.cpuPercent" ? n : 1250
                let batteryWord = row.field == "systemtelemetry.batteryLevel" ? n : 500
                let thermalWord = row.field == "systemtelemetry.thermalState" ? n : 1
                let words: [UInt64] = [cpuWord &* Self.prime, 7, 7, thermalWord &* 0x10000 &+ batteryWord]
                #expect(got.fingerprint == expectedFingerprint(words), Comment(rawValue: note))
            case "screentime.usageSeconds":
                let x = try #require(Int(row.input), Comment(rawValue: note))
                let n = try #require(UInt64(row.narrowed), Comment(rawValue: note))
                let sample = ScreenTimeSample(appBundleId: "com.example", categoryIdentifier: "social",
                                              usageSeconds: x, pickups: 2, notifications: 3,
                                              windowStart: 0, windowEnd: 60)
                let got = ScreenTimeExtractor(hyperplanes: family).extract(sample, hlc: hlc(1), rowId: id)
                let words: [UInt64] = [FNV.hash64("com.example"), FNV.hash64("social"), n, 2 &* 0x100 &+ 3]
                #expect(got.fingerprint == expectedFingerprint(words), Comment(rawValue: note))
            default:
                Issue.record("unknown field \(row.field)")
            }
        }
        // Every field the table names ran; a silently skipped field would hide a trap.
        #expect(seen == ["healthkit.endDate": 9, "eventkit.startDate": 8, "healthkit.value": 4,
                         "corelocation.latitude": 5, "corelocation.altitude": 6,
                         "systemtelemetry.cpuPercent": 5, "systemtelemetry.batteryLevel": 3,
                         "systemtelemetry.thermalState": 2, "screentime.usageSeconds": 2])
    }
}
