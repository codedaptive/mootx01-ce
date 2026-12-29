import Foundation
import Testing
import IntellectusLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// GLKTelemetrySuite §5: open emits a noun_count snapshot tagged with the estate.

extension GLKTelemetrySuite {
    // MARK: - §5 Noun count snapshot

    @Suite("§5 GLKTelemetry — noun count snapshot")
    struct NounCountTests {

        /// open() emits a noun_count=0 metric for a fresh estate.
        @Test("open emits noun_count=0 for a fresh estate when monitoring is enabled")
        func openEmitsZeroNounCountForFreshEstate() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let kit = GeniusLocusKit()
                let storage = makeStorage()
                let handle = try await kit.open(storage: storage, owner: testOwner, now: testSupportEstateInstant)

                // Filter to THIS estate's noun_count by its estate_id tag.
                // withIntellectusLock serialises tests that ENABLE monitoring,
                // but a concurrent non-telemetry test opening its own estate
                // during this enabled window emits its own noun_count into the
                // shared global sink — a different estate_id. Counting only our
                // estate's metric makes the exact-count assertion correct
                // regardless of such leaks (the metric carries estate_id; see
                // the sibling tag test), which is more robust than requiring
                // every emit-crossing test in the suite to hold the lock.
                let myEstateID = handle.estateUUID.uuidString
                let nounCountMetrics = sink.metrics(named: "geniuslocus.estate.noun_count").filter {
                    if case let .metric(_, _, tags, _) = $0 { return tags["estate_id"] == myEstateID }
                    return false
                }
                #expect(nounCountMetrics.count == 1,
                    "open() must emit exactly 1 noun_count metric for this estate; got \(nounCountMetrics.count)")

                if case let .metric(_, value, _, _) = nounCountMetrics.first! {
                    #expect(value == 0.0,
                        "noun_count must be 0 for a fresh estate; got \(value)")
                }
            }
        }

        /// noun_count metric carries the correct estate_id tag.
        @Test("noun_count metric carries correct estate_id tag")
        func nounCountCarriesEstateIDTag() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let kit = GeniusLocusKit()
                let storage = makeStorage()
                let handle = try await kit.open(storage: storage, owner: testOwner, now: testSupportEstateInstant)

                // Match by THIS estate's estate_id rather than taking .first,
                // which under the parallel runner could be a concurrent test's
                // leaked noun_count for a different estate (see the sibling
                // count test for the full rationale).
                let myEstateID = handle.estateUUID.uuidString
                let mine = sink.metrics(named: "geniuslocus.estate.noun_count").first {
                    if case let .metric(_, _, tags, _) = $0 { return tags["estate_id"] == myEstateID }
                    return false
                }
                if mine != nil {
                    #expect(Bool(true), "noun_count carries this estate's estate_id tag")
                } else {
                    Issue.record("no noun_count metric emitted for this estate")
                }
            }
        }
    }
}
