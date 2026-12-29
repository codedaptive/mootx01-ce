// AriaV2RecallLensRequest+Schemas.swift — the per-operation argument schemas.

import AriaMCPWire
import CognitionKit
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

extension AriaV2RecallLensRequest {
    private static let estate: [String: Kind] = ["estate_id": .uuid]
    private static func schema(_ required: Set<String> = [], _ keys: [String: Kind]) -> Schema {
        Schema(required: required, keys: estate.merging(keys) { _, new in new })
    }
    private static let recall: [String: Kind] = ["query": .string, "limit": .positiveInteger, "filter": .string, "wing": .string]
    static let schemas: [AriaV2RecallLensOperation: Schema] = [
        .recallPrecise: schema(["query"], recall.merging(["pool": .positiveInteger, "composition": .string]) { _, n in n }),
        .recallTemporal: schema(["query"], recall.merging(["window": .string, "from": .string, "to": .string, "pool": .positiveInteger, "grab": .string]) { _, n in n }),
        .recallConnected: schema(["query"], recall.merging(["depth": .positiveInteger]) { _, n in n }),
        // cue names the neighbourhood, query is searched inside it; both required.
        .recallScoped: schema(["cue", "query"], recall.merging(["cue": .string]) { _, n in n }),
        // The three slots are required (no presets); their nested grammar is
        // AriaV2ComposedRecallArguments. No `filter`: the lifecycle is the
        // recall default, narrowed by `wing` and the start_date / end_date window.
        .recallComposed: schema(["query", "gather", "sequence", "select"], [
            "query": .string, "gather": .array, "combine": .string, "sequence": .object, "select": .object,
            "limit": .positiveInteger, "unit_budget_chars": .positiveInteger, "wing": .string]),
        // frontier_k shares the .positiveInteger kind used on moot_memory_search;
        // the shaped-recall engine clamps [64, 256] internally.
        // `room` is a room name inside `wing` (it narrows the same filter the
        // wing does); `room_id` is the topic_routed preset's room UUID.
        .recallShaped: schema(["query"], recall.merging(["preset": .string, "frontier_k": .positiveInteger, "signal": .object, "mode": .string, "expand": .string, "wing_id": .uuid, "room_id": .uuid, "room": .string]) { _, n in n }),
        .recallDistilled: schema(["query"], recall.merging(["compression": .string, "target_tokens": .positiveInteger, "compression_work_limit": .positiveInteger, "preservation": .string, "echo_query": .boolean]) { _, n in n }),
        .recallVague: schema(["query"], recall.merging(["echo_query": .boolean]) { _, n in n }),
        .recallWalk: schema(["query"], recall.merging(["echo_query": .boolean]) { _, n in n }),
        // Public-v2 retains its documented string wire fields. The fixed
        // provider admits native integer/bool forms before building this
        // shared v2 request.
        .lensKeystones: schema(["wing"], ["wing": .string, "topK": .positiveIntegerOrString, "keystoneOnly": .booleanOrString]),
        .lensConstellation: schema(["wing"], ["wing": .string]),
        .lensFreeAssociation: schema(["wing", "seed_memory_id"], ["wing": .string, "seed_memory_id": .uuid, "walkLength": .string, "k": .string]),
        .lensThemeWeather: schema([], [:]), .lensLatentThemes: schema([], [:]),
        .lensBias: schema([], ["reference": .array]), .lensDrift: schema(["splitAt"], ["splitAt": .string]),
        .lensNodeMotion: schema(["memory_id"], ["memory_id": .uuid]), .lensCohesion: schema([], ["dataset_id": .uuid]), .lensContradiction: schema([], [:]),
        .lensTrustSynthesis: schema([], ["limit": .positiveInteger]), .lensPartialCue: schema(["anchor_memory_id"], ["anchor_memory_id": .uuid, "limit": .positiveInteger, "mode": .string]),
        .lensAnticipate: schema(["targetKind"], ["targetKind": .string, "limit": .positiveInteger]), .lensSuccessors: schema(["wing", "anchor_memory_id"], ["wing": .string, "anchor_memory_id": .uuid, "limit": .positiveInteger]),
        .lensOverlap: schema(["comparison_estate_id"], ["comparison_estate_id": .uuid]), .lensDivergence: schema(["comparison_estate_id"], ["comparison_estate_id": .uuid]),
        .lensAssociations: schema([], ["dataset_id": .uuid, "limit": .positiveInteger]), .lensConcepts: schema([], ["recall_limit": .positiveInteger, "limit": .positiveInteger]), .lensApriori: schema([], ["limit": .positiveInteger]),
        .lensMoment: schema(["windowStart", "windowEnd"], ["windowStart": .string, "windowEnd": .string, "comparison_windows": .string]),
        .lensRhythm: schema(["bit", "bucketSeconds", "bucketCount", "endingAt"], ["bit": .string, "bucketSeconds": .string, "bucketCount": .string, "endingAt": .string]),
        .lensPrecedence: schema(["windowStart", "windowEnd", "targetField", "targetValue"], ["windowStart": .string, "windowEnd": .string, "targetField": .string, "targetValue": .string]),
        .lensComplexity: schema(["fieldA"], ["fieldA": .string, "fieldB": .string, "dataset_id": .uuid]),
    ]
}
