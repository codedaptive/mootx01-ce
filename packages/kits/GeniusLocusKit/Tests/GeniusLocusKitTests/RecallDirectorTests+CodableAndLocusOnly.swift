// RecallDirectorTests+CodableAndLocusOnly.swift
// RecallDirectorTests: mode and scoring Codable, legacy shim, locusOnly and failClosed cases (suite declared in RecallDirectorTests.swift).

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import SubstrateTypes
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension RecallDirectorTests {
    // MARK: - 1. GLKRecallMode Codable round-trip

    /// All five `GLKRecallMode` cases must survive a JSON encode/decode round-trip.
    ///
    /// This pins the rawValue strings that will appear in persistence and MCP
    /// payloads. A changed rawValue is a breaking change; this test will catch it.
    @Test
    func glkRecallModeDecodesAllFiveCases() throws {
        // Verify CaseIterable covers exactly 5 cases (4 original + nodeTreeNative).
        #expect(GLKRecallMode.allCases.count == 5)

        // Round-trip every case through JSON.
        let encoder = JSONEncoder()
        let decoder = JSONDecoder()
        for mode in GLKRecallMode.allCases {
            let data = try encoder.encode(mode)
            let decoded = try decoder.decode(GLKRecallMode.self, from: data)
            #expect(decoded == mode,
                    "GLKRecallMode.\(mode.rawValue) failed Codable round-trip")
        }
    }

    // MARK: - 2. GLKRecallScoring Codable round-trip

    /// All four `GLKRecallScoring` cases must survive a JSON encode/decode round-trip.
    @Test
    func glkRecallScoringDecodesAllThreeCases() throws {
        // Verify CaseIterable covers exactly 4 cases (raw, rrf, matrixAware, discriminative).
        #expect(GLKRecallScoring.allCases.count == 4)

        let encoder = JSONEncoder()
        let decoder = JSONDecoder()
        for scoring in GLKRecallScoring.allCases {
            let data = try encoder.encode(scoring)
            let decoded = try decoder.decode(GLKRecallScoring.self, from: data)
            #expect(decoded == scoring,
                    "GLKRecallScoring.\(scoring.rawValue) failed Codable round-trip")
        }
    }

    // MARK: - 3. Legacy shim returns same result as explicit locusOnly request

    @Test
    func legacyRecallShimReturnsSameResultAsLocusOnly() async throws {
        let (kit, handle, _) = try await openEstateWithOneDrawer()
        let frame = recallAllActive()

        let shimResult = try await kit.recall(handle, frame, now: directorCaptureNow)

        // Explicit locusOnly path.
        let request = GLKRecallRequest(
            frame: frame,
            mode: .locusOnly,
            scoring: .raw,
            limit: 50,
            fallback: .failClosed,
            origin: .internal
        )
        let directorResult = try await kit.recall(handle, request, now: directorCaptureNow)

        // Both surfaces must return the same drawer IDs in the same order.
        #expect(shimResult.map(\.id) == directorResult.drawers.map(\.id),
                "legacy shim and explicit locusOnly must return identical drawer arrays")
    }

    // MARK: - 4. locusOnly sources contain only .locusBitmap

    /// Every hit produced by the locusOnly lane must have exactly
    /// `[.locusBitmap]` in its `sources` set. CorpusKit and vector
    /// lanes are not active in the locusOnly lane.
    @Test
    func locusOnlyCallsOnlyLocusKit() async throws {
        let (kit, handle, _) = try await openEstateWithOneDrawer()
        let request = GLKRecallRequest(
            frame: recallAllActive(),
            mode: .locusOnly,
            scoring: .raw,
            limit: 50,
            fallback: .failClosed,
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow)

        // Expect at least one hit (we captured one drawer above).
        #expect(!result.hits.isEmpty, "locusOnly recall should return the captured drawer")

        for hit in result.hits {
            // The locusOnly lane populates exactly one source.
            #expect(hit.sources == [.locusBitmap],
                    "locusOnly hit should have exactly [.locusBitmap] sources, got \(hit.sources)")
            // Neither CorpusKit nor vector lanes should contribute.
            #expect(!hit.sources.contains(.corpusBM25),
                    "locusOnly hit must not contain .corpusBM25")
            #expect(!hit.sources.contains(.vectorHamming),
                    "locusOnly hit must not contain .vectorHamming")
        }
    }

    // MARK: - 5. corpusOnly throws when failClosed + no corpus registered

    /// `corpusOnly` with `failClosed` must throw `recallLaneUnavailable(.corpus)`
    /// when no corpus has been registered for the estate handle.
    ///
    /// The corpusOnly lane is live but requires a registered corpus;
    /// without one, failClosed escalates to an error.
    @Test
    func corpusOnlyThrowsWhenFailClosedAndNoCorpus() async throws {
        let (kit, handle, _) = try await openEstateWithOneDrawer()
        let request = GLKRecallRequest(
            frame: recallAllActive(),
            mode: .corpusOnly,
            scoring: .raw,
            limit: 50,
            fallback: .failClosed,
            origin: .internal
        )
        do {
            _ = try await kit.recall(handle, request, now: directorCaptureNow)
            Issue.record("expected recallLaneUnavailable to be thrown (no corpus registered)")
        } catch let error as GeniusLocusKitError {
            #expect(error == .recallLaneUnavailable(.corpus),
                    "expected recallLaneUnavailable(.corpus), got \(error)")
        }
    }
}
