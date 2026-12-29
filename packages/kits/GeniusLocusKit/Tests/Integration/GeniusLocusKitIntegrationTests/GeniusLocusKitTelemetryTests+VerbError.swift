import Foundation
import Testing
import IntellectusLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// GLKTelemetrySuite §6: a stale-handle close emits no verb_error metric.

extension GLKTelemetrySuite {
    // MARK: - §6 Verb error

    @Suite("§6 GLKTelemetry — verb error")
    struct VerbErrorTests {

        /// A verb failure on a stale handle (estateNotOpen) does not emit a
        /// verb_error metric — that is a routing error, not a verb error.
        @Test("stale handle error does not emit verb_error metric")
        func staleHandleDoesNotEmitVerbError() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let kit = GeniusLocusKit()
                let storage = makeStorage()
                let handle = try await kit.open(storage: storage, owner: testOwner, now: testSupportEstateInstant)
                try await kit.close(handle)

                // Now try to use the stale handle — close() on an already-closed
                // handle raises estateNotOpen. estateNotOpen is a routing error
                // (handle not in registry), not a verb dispatch error, so remap()
                // is never called and no verb_error metric must be emitted.
                do {
                    try await kit.close(handle)
                    Issue.record("expected estateNotOpen but no error thrown")
                } catch let err as GeniusLocusKitError {
                    if case .estateNotOpen = err {
                        // Expected — routing error, no verb_error metric.
                        #expect(sink.metrics(
                                named: "geniuslocus.estate.verb_error", estateID: handle.estateUUID).count == 0,
                            "estateNotOpen must not emit a verb_error metric for this estate")
                    } else {
                        Issue.record("unexpected GeniusLocusKitError: \(err)")
                    }
                } catch {
                    Issue.record("unexpected error type: \(error)")
                }
            }
        }
    }
}
