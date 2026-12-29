// GLKRecordedFixture.swift
//
// A recording of GeniusLocusKit's real read output for the PreciseRecall and
// DistilledRecall estate tests (S-379 item 2), and how the recorder writes it.
// The tests replay it through the read seam (`RecipeEstateReads`), so they run
// the recipe's own shaping over GLK's real coarse pool with no estate open.
//
// Fixtures/glk_recall_recording.json holds one snapshot per estate state: the
// captured contents and their drawer ids in capture order, and every read the
// recipes made of that estate (scored recalls keyed by their request,
// provisioned tuning, room display names, hydrated bodies). Its `source` object
// names the GLK SPEC version, the git HEAD, the inputs and the command that
// recorded it. Replay throws `FakeUnscripted` on any read the recording does
// not hold, so a passing replay shows the recording covers every read.
//
// The recorder runs only with CK_RECORD_GLK_FIXTURES=1. It seeds each estate,
// runs every recipe call through a fake that forwards
// each read 1:1 to the GLK actor (the same witness production uses) and records
// it, then decodes the encoded bytes, replays every call through a fresh fake,
// requires the replayed output to equal the real one, and only then writes
// the file.
//
// This file holds the recording's type. The recorder is GLKRecallRecorder.swift,
// its plan RecordingPlan.swift with the precise-estate seeding in
// RecordingPlan+PreciseEstate.swift, the replay GLKRecallRecording+Snapshot.swift.
// Over 150 lines: the recording's one Codable type with its nested records.

import Foundation
@testable import GeniusLocusKit
import LocusKit
@testable import CognitionKit
import CognitionKitTestSupport

// MARK: - The recording

struct GLKRecallRecording: Codable {

    /// Where the recording came from and how to make it again.
    struct Source: Codable {
        let glkSpecVersion: String
        let gitHead: String
        let worktree: String
        let command: String
        let inputs: [SnapshotInputs]
    }

    /// One estate state: what was captured into it, its provisioned tuning, and
    /// the recipe calls made against it.
    struct SnapshotInputs: Codable {
        let snapshot: String
        let contents: [String]
        let provisionedTuning: RecallTuningManifest?
        /// The snapshot whose estate this one reuses (after provisioning), if any.
        let estateOf: String?
        let runs: [RunInputs]
    }

    /// One recipe call. `recipe` is `precise` (filter `.unconfirmed`) or
    /// `distilled` (the Input defaults: filter `.currentlyBelieve`, limit 20).
    struct RunInputs: Codable {
        let recipe: String
        let query: String
        let limit: Int?
        let pool: Int?
        let composition: String?
    }

    /// `RecallScoreVector`, every column.
    struct Score: Codable {
        let locus, bm25, vector, fieldFit, coOccurrence, temporal, graph, preference: Float
        let redundancyPenalty, final, dense, span, cross: Float
        let hammingDistance: Int

        init(_ s: RecallScoreVector) {
            locus = s.locus; bm25 = s.bm25; vector = s.vector; fieldFit = s.fieldFit
            coOccurrence = s.coOccurrence; temporal = s.temporal; graph = s.graph
            preference = s.preference; redundancyPenalty = s.redundancyPenalty; final = s.final
            dense = s.dense; span = s.span; cross = s.cross; hammingDistance = s.hammingDistance
        }

        var vectorValue: RecallScoreVector {
            RecallScoreVector(
                locus: locus, bm25: bm25, vector: vector, fieldFit: fieldFit,
                coOccurrence: coOccurrence, temporal: temporal, graph: graph, preference: preference,
                redundancyPenalty: redundancyPenalty, final: final, hammingDistance: hammingDistance,
                dense: dense, span: span, cross: cross)
        }
    }

    struct Hit: Codable {
        let id: String
        let drawer: Drawer?
        let sources: [RecallEvidencePath]
        let score: Score
    }

    /// The request fields a recall is keyed by.
    struct RequestKey: Codable, Equatable {
        let queryText: String?
        let limit: Int
        let traceLimit: Int?
        let door: String?
        let mode: String
        let scoring: String
        let hydration: String
        let frameLimit: Int?

        init(_ r: GLKRecallRequest) {
            queryText = r.queryText; limit = r.limit; traceLimit = r.traceLimit; door = r.door
            mode = String(describing: r.mode); scoring = String(describing: r.scoring)
            hydration = String(describing: r.frame.hydrationLevel); frameLimit = r.frame.limit
        }
    }

    struct Recall: Codable {
        let request: RequestKey
        let hits: [Hit]
        let anchorUDC: String?
        let anchorQID: String?
    }

    struct RoomName: Codable { let wing: String; let room: String }

    struct NodeNamesCall: Codable {
        let parentNodeIds: [String]
        let names: [String: RoomName]
    }

    /// Every read made of one estate state.
    struct Snapshot: Codable {
        let name: String
        var contents: [String]
        var ids: [String]
        var tuning: RecallTuningManifest?
        var recalls: [Recall] = []
        var nodeNames: [NodeNamesCall] = []
        var hydrated: [String: String] = [:]
        var hydrateRequested: [String] = []
    }

    let source: Source
    let snapshots: [Snapshot]

    static let url = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent()
        .appendingPathComponent("Fixtures")
        .appendingPathComponent("glk_recall_recording.json")

    static func encoder() -> JSONEncoder {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        // Unscored span and cross columns are NaN.
        encoder.nonConformingFloatEncodingStrategy = .convertToString(
            positiveInfinity: "inf", negativeInfinity: "-inf", nan: "nan")
        return encoder
    }

    static func decode(_ data: Data) throws -> GLKRecallRecording {
        let decoder = JSONDecoder()
        decoder.nonConformingFloatDecodingStrategy = .convertFromString(
            positiveInfinity: "inf", negativeInfinity: "-inf", nan: "nan")
        return try decoder.decode(GLKRecallRecording.self, from: data)
    }

    private static let loaded = Result { try decode(Data(contentsOf: url)) }

    /// The recorded snapshot `name` from the fixture file.
    static func snapshot(_ name: String) throws -> Snapshot {
        let recording = try loaded.get()
        guard let snapshot = recording.snapshots.first(where: { $0.name == name }) else {
            throw FakeUnscripted(verb: "snapshot \(name)")
        }
        return snapshot
    }
}
