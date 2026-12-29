// FirstCaptureWarmupTests.swift
//
// Seam test for the first-capture warm-up: `GeniusLocusKit.open` awaits
// `GeniusLocusKit.fdcReadiness` (see FDCReadiness.swift), so the first capture
// of unclassified content after open does not pay the FDC load in the request.
//
// The test drives the real open path and the real classifying capture
// (`capture(_:_:mode:now:)` with the "000" sentinel). It adds no warm-up of its
// own and does not wait for one: open itself returns only after the load.
// It then times the first capture against several later ones.
//
// Discrimination: the FDC bundle is a process global, so the timing
// assertion discriminates only when this suite runs alone in its process
// (`--filter FirstCaptureWarmupTests`). In a full-suite run another test may
// have loaded the bundle first and every capture is fast either way. The
// `isLoaded` assertion discriminates in every run: without the await in open
// nothing in the kit starts the gate.

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

@Suite("FirstCaptureWarmupTests: open warms the FDC classifier off the cooperative pool")
struct FirstCaptureWarmupTests {

    private static let writeInstant = Date(timeIntervalSince1970: 1_800_000_000)

    /// The first capture may cost at most this many times the median of the
    /// later captures. With the warm-up the captures run level; without it the
    /// first pays the whole FDC load, which is far more than 5x a later
    /// capture. 5x leaves wide headroom for scheduler noise and still fails
    /// the unwarmed case.
    private static let maxFirstToLaterRatio = 5.0

    /// Absolute slack added to the ratio bound, in seconds. A later capture of
    /// a few milliseconds makes a pure ratio brittle, and a loaded machine can
    /// stall any single capture for a moment. The load takes seconds; the
    /// slack covers that stall and still leaves a missing warm-up failing the
    /// bound.
    private static let slackSeconds = 1.0

    /// Later captures timed for the reference. The median of several, not one
    /// second capture, so one capture stalled by machine load does not move
    /// the bound in either direction.
    private static let laterContents = [
        "Photosynthesis converts light into chemical energy.",
        "The river carried silt down to the delta every spring.",
        "A violin has four strings tuned in perfect fifths.",
        "Granite forms when magma cools slowly underground.",
        "The library opens at nine and closes at six.",
    ]

    private func unclassifiedFrame(_ content: String) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: "first-capture-warmup",
            latticeAnchor: .udc("000"),
            addedBy: "first-capture-warmup-tests",
            embeddingModelID: "test-model-v1"
        )
    }

    private func seconds(_ d: Duration) -> Double {
        let c = d.components
        return Double(c.seconds) + Double(c.attoseconds) / 1e18
    }

    /// After open, the first unclassified capture runs in the same order of
    /// time as the later ones.
    @Test
    func firstCaptureAfterOpenDoesNotPayTheClassifierLoad() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "first-capture-warmup-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)

        let clock = ContinuousClock()
        let openStart = clock.now
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        let openTime = seconds(clock.now - openStart)

        // open is the only caller of the gate in the kit. An #expect, not a
        // #require, so a run without the warm-up still times the captures
        // and reports the gap it was written to catch.
        #expect(GeniusLocusKit.fdcReadiness.isLoaded,
                "open must finish the FDC warm-up before it returns")

        let first = seconds(try await clock.measure {
            _ = try await kit.capture(
                handle, unclassifiedFrame("The quick brown fox jumps over the lazy dog."),
                mode: .regular, now: Self.writeInstant)
        })
        var later: [Double] = []
        for content in Self.laterContents {
            later.append(seconds(try await clock.measure {
                _ = try await kit.capture(handle, unclassifiedFrame(content), mode: .regular, now: Self.writeInstant)
            }))
        }
        let second = later[0]
        let median = later.sorted()[later.count / 2]
        print("FirstCaptureWarmupTests: open \(openTime) s, first capture \(first) s, second capture \(second) s, median of later \(median) s")

        #expect(first <= median * Self.maxFirstToLaterRatio + Self.slackSeconds,
                "first capture \(first) s against later median \(median) s: the classifier load was paid in the request")
        try await kit.close(handle)
    }
}
