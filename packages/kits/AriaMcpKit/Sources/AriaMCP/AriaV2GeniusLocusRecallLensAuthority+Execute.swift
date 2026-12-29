// AriaV2GeniusLocusRecallLensAuthority+Execute.swift — the recall dispatch `execute(_:)`.
// Over 150 lines: one function, `execute(_:)`, whose body is a single switch. Splitting it would need
// new per-case helper functions, a restructure rather than a move, so it stays whole.

import AriaMCPWire
import CognitionKit
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import ServingLib

extension AriaV2GeniusLocusRecallLensAuthority {
    public func execute(_ request: AriaV2RecallLensRequest) async throws -> AriaV2RecallLensOutcome {
        guard request.estateID == nil || request.estateID == handle.estateUUID else {
            throw AriaV2InvalidArgument(path: "estate_id", message: "The requested estate is not available to this caller.").jsonRPCError
        }
        switch request.operation {
        case .recallPrecise:
            return try await precise(request)
        case .recallConnected:
            let a = request.arguments; let f = try await filter(a["filter"]?.stringValue)
            // `wing` controls only the tunnel side of ConnectedRecall. The anchor
            // search stays caller-filtered and estate-wide (pinned by the shared
            // vector aria_v2_connected_recall_parity_vector.json): folding the wing
            // into the anchor filter hides an eligible anchor before the walk starts.
            // The withheld count is taken over the wing-scoped frame.
            let scoped = a["wing"]?.stringValue.map { LocusKit.Filter.all([f, .inWing($0)]) } ?? f
            // `depth` is the walk length per anchor (steps); omitted means the
            // recipe default (4000). The recipe clamps to its own ceiling (50000).
            let steps = a["depth"]?.integerValue.map { Int($0) } ?? ConnectedRecall.defaultSteps
            let rows = try await ConnectedRecall.run(kit: kit, handle: handle, query: a["query"]!.stringValue!, wing: a["wing"]?.stringValue ?? "", filter: f, limit: Int(a["limit"]?.integerValue ?? 20), steps: steps, now: now)
            try await AriaV2Withheld.recall(kit: kit, handle: handle, frame: .init(
                filterChain: [scoped], hydrationLevel: .full, limit: max(Int(a["limit"]?.integerValue ?? 20), 20)), now: now)
            return try await projectedResult(
                rows.map { .init(id: $0.id, retrievalSource: $0.source, spanHit: $0.spanHit) },
                filterChain: [f], label: "connected recall")
        case .recallScoped:
            let a = request.arguments; let f = try await filter(a["filter"]?.stringValue)
            // An empty cue names no neighbourhood; refuse it rather than
            // answer with the empty surface, the way an empty query is refused.
            let cue = (a["cue"]?.stringValue ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
            guard !cue.isEmpty else {
                throw AriaV2InvalidArgument(path: "cue", message: "Argument 'cue' must not be empty.").jsonRPCError
            }
            let wing = a["wing"]?.stringValue ?? ""
            let limit = Int(a["limit"]?.integerValue ?? 20)
            // Two stages, both under the caller's filter and wing: the cue
            // finds the neighbourhood, the query is searched inside it
            // (CognitionKit ScopedRecall). The withheld count is taken over
            // the wing-scoped frame the search stage runs under, as the other
            // recall operations do.
            let rows = try await ScopedRecall.run(
                kit: kit, handle: handle, cue: cue, query: a["query"]!.stringValue!,
                filter: f, wing: wing, limit: limit, now: now)
            let scoped: LocusKit.Filter = wing.isEmpty ? f : .all([f, .inWing(wing)])
            try await AriaV2Withheld.recall(kit: kit, handle: handle, frame: .init(
                filterChain: [scoped], hydrationLevel: .full, limit: max(limit, 20)), now: now)
            return try await projectedResult(
                rows.map { .init(id: $0.id, score: $0.score, retrievalSource: $0.source, spanHit: $0.spanHit) },
                filterChain: [f], control: discrimination(rows.map(\.score)), label: "scoped recall")
        case .recallComposed:
            // The recall default lifecycle and the call's start_date / end_date
            // window, then the server's authorization narrowing and `wing`.
            // `end_date` is the as-of instant, floored to the whole second so a
            // time_window threshold reads the epoch-second instant the wire contract uses.
            let a = request.arguments
            let base = try await filter(nil)
            let authorized = authorizationFilter.map { LocusKit.Filter.all([base, $0]) } ?? base
            let placed = a["wing"]?.stringValue.map { LocusKit.Filter.all([authorized, .inWing($0)]) } ?? authorized
            let asOf = try await AriaV2EventWindow.window()?.end.map {
                Date(timeIntervalSince1970: ($0.timeIntervalSince1970).rounded(.down))
            }
            return try await AriaV2ComposedRecall.run(
                kit: kit, handle: handle, arguments: a, filter: placed, asOf: asOf, now: now)
        case .recallShaped:
            let a = request.arguments; let f = try await filter(a["filter"]?.stringValue)
            if let signal = request.selectedSignal {
                let authorized = authorizationFilter.map { LocusKit.Filter.all([f, $0]) } ?? f
                let scoped = Self.shapedPlace(authorized, a)
                let output = try await ShapedRecall().run(input: .init(
                    query: a["query"]!.stringValue!, signal: signal, mode: "only",
                    filter: scoped, limit: min(Int(a["limit"]?.integerValue ?? 20), 50), now: now,
                    frontierK: a["frontier_k"]?.integerValue.map(Int.init)), estate: handle, kit: kit)
                guard let selected = output.selectedSignalResult else {
                    throw JSONRPCError(code: JSONRPCErrorCode.internalError, message: "Selected signal result is missing.")
                }
                if selected.resultKind != "sources" {
                    var items: [JSONValue] = []
                    for item in selected.items {
                        if selected.resultKind == "terms" {
                            items.append(.object(["id": .string(item.id), "term": .string(item.content),
                                "wingID": .string(item.room), "score": .double(item.score)]))
                            continue
                        }
                        guard selected.resultKind == "containers", let container = item.container else { continue }
                        let members = item.topic?.memberSourceIDs ?? container.representativeSources.map(\.id)
                        // Validate every topic member, not only the displayed representatives.
                        var visible = Set<String>()
                        var evidence: [JSONValue] = []
                        for member in members {
                            let projected = try await projectedResult([.init(id: member, score: item.score)],
                                filterChain: [scoped], label: "selected evidence", verbatimSourceEvidence: true)
                            for row in projected.data.objectValue?["results"]?.arrayValue ?? [] {
                                guard row.objectValue?["bestSpan"]?.stringValue != nil else { continue }
                                visible.insert(member)
                                if container.representativeSources.contains(where: { $0.id == member }) { evidence.append(row) }
                            }
                        }
                        guard !evidence.isEmpty, Set(members).isSubset(of: visible) else { continue }
                        var row: [String: JSONValue] = ["id": .string(item.id), "label": .string(item.content),
                            "scopeID": .string(item.room), "score": .double(item.score), "evidence": .array(evidence)]
                        if let topic = item.topic { row["topic"] = try JSONValue.parse(JSONEncoder().encode(topic)) }
                        items.append(.object(row))
                    }
                    return .init(data: .object(["resultKind": .string(selected.resultKind), "items": .array(items),
                        "readReceipt": try JSONValue.parse(JSONEncoder().encode(selected.readReceipt))]),
                        compactText: "Returned \(items.count) selected signal result(s).")
                }
                // Project source IDs through the same current-source privacy
                // gate as other recall tools. Never serialize GLK's raw bodies.
                let projected = try await projectedResult(
                    selected.items.map { .init(id: $0.id, score: $0.score) },
                    filterChain: [scoped], label: "selected signal", verbatimSourceEvidence: true)
                return .init(data: .object([
                    "resultKind": .string(selected.resultKind),
                    "items": projected.data.objectValue?["results"] ?? .array([]),
                    "readReceipt": try JSONValue.parse(JSONEncoder().encode(selected.readReceipt)),
                ]), compactText: projected.compactText)
            }
            let preset = a["preset"]?.stringValue ?? "balanced"
            // Presets are a closed set, so the refusal names it. The message keeps
            // the contract's phrase, and the list rides in
            // `allowed` as well, since a caller reading either should be able to
            // fix the call without a second round trip.
            if ShapedRecall.assistedPresetNames.contains(preset) {
                let scope: SignalScope
                if preset == "topic_routed" {
                    guard let roomID = a["room_id"]?.stringValue else {
                        throw AriaV2InvalidArgument(path: "room_id", message: "topic_routed requires a room UUID.").jsonRPCError
                    }
                    scope = .room(roomID)
                } else if preset == "lexicon_expanded" {
                    guard let wingID = a["wing_id"]?.stringValue else {
                        throw AriaV2InvalidArgument(path: "wing_id", message: "lexicon_expanded requires a wing UUID.").jsonRPCError
                    }
                    scope = .wing(wingID)
                } else { scope = .estate }
                let authorized = authorizationFilter.map { LocusKit.Filter.all([f, $0]) } ?? f
                let scoped = Self.shapedPlace(authorized, a)
                let assisted = try await ShapedRecall().runAssisted(query: a["query"]!.stringValue!,
                    preset: preset, scope: scope, filter: scoped, limit: Int(a["limit"]?.integerValue ?? 20),
                    frontierK: a["frontier_k"]?.integerValue.map(Int.init), now: now,
                    estate: handle, kit: kit)
                let projected = try await projectedResult(assisted.output.matches.map { .init(id: $0.id, score: $0.score, spanHit: $0.spanHit) },
                    filterChain: [scoped], label: "assisted recall")
                var data = projected.data.objectValue ?? [:]
                var capabilities = data["capabilities"]?.objectValue ?? [:]
                capabilities["routing"] = try JSONValue.parse(JSONEncoder().encode(assisted.receipt))
                data["capabilities"] = .object(capabilities)
                return .init(data: .object(data), compactText: projected.compactText)
            }
            guard RecallShape.presetNames.contains(preset) else {
                throw AriaV2InvalidArgument(
                    path: "preset",
                    message: "unknown preset '\(AriaV2InvalidArgument.echo(preset))'; valid presets: "
                        + Set(RecallShape.presetNames).union(ShapedRecall.assistedPresetNames).sorted().joined(separator: ", "),
                    allowed: Set(RecallShape.presetNames).union(ShapedRecall.assistedPresetNames).sorted()).jsonRPCError
            }
            // Thread frontier_k through to the engine; absent means nil (engine default formula).
            let frontierK = a["frontier_k"]?.integerValue.map { Int($0) }
            let query = a["expand"]?.stringValue == "lexicon"
                ? try await kit.expandWingLexiconQuery(handle, query: a["query"]!.stringValue!,
                    wingID: a["wing_id"]!.stringValue!, maxExpansionTerms: 8, maxUTF8Bytes: 256).text
                : a["query"]!.stringValue!
            // The wing (and the room inside it) narrows the recall's filter, so
            // every lane reads the same place, and the withheld count is taken
            // over that same frame.
            let placed = Self.shapedPlace(f, a)
            let rows = try await ShapedRecall().run(input: .init(query: query, preset: preset, filter: placed, limit: Int(a["limit"]?.integerValue ?? 20), now: now, frontierK: frontierK), estate: handle, kit: kit).matches
            try await AriaV2Withheld.recall(kit: kit, handle: handle, frame: .init(
                filterChain: [placed],
                hydrationLevel: .full, limit: Int(a["limit"]?.integerValue ?? 20), ordering: .byEventTimeDesc), now: now)
            return try await projectedResult(
                rows.map { .init(id: $0.id, score: $0.score, spanHit: $0.spanHit) },
                control: discrimination(rows.map(\.score)), label: "shaped recall")
        case .recallDistilled:
            let a = request.arguments
            let scorer = await RecallTokenScorerRegistry.shared.scorer(for: handle)
            let strategy: CompressionStrategy
            switch a["compression"]?.stringValue ?? (scorer == nil ? "deterministic" : "learned_preferred") {
            case "deterministic": strategy = .deterministic
            case "learned_preferred": strategy = .learnedPreferred
            case "learned_required": strategy = .learnedRequired
            default: throw AriaV2InvalidArgument(path: "compression", message: "Unknown compression strategy.").jsonRPCError
            }
            let policy: PreservationPolicy
            switch a["preservation"]?.stringValue ?? "bounded" {
            case "bounded": policy = .bounded
            case "complete_source_on_failure": policy = .completeSourceOnFailure
            default: throw AriaV2InvalidArgument(path: "preservation", message: "Unknown preservation policy.").jsonRPCError
            }
            let compressionWorkLimit = Int(a["compression_work_limit"]?.integerValue ?? 16384)
            guard compressionWorkLimit <= 16384 else {
                throw AriaV2InvalidArgument(path: "compression_work_limit", message: "Maximum is 16384 input words.").jsonRPCError
            }
            let out = try await DistilledRecall().run(input: .init(query: a["query"]!.stringValue!,
                referenceExpansionLimits: referenceExpansionLimits, now: now,
                filter: try await filter(a["filter"]?.stringValue), limit: Int(a["limit"]?.integerValue ?? 20),
                compressionStrategy: strategy, targetTokens: a["target_tokens"]?.integerValue.map(Int.init),
                preservationPolicy: policy, compressionWorkLimit: compressionWorkLimit), estate: handle, kit: kit, scorer: scorer)
            try await AriaV2Withheld.recall(kit: kit, handle: handle, frame: .init(
                filterChain: [try await filter(a["filter"]?.stringValue)], hydrationLevel: .full,
                limit: Int(a["limit"]?.integerValue ?? 20)), now: now)
            return try await projectedResult(
                out.matches.map {
                    .init(id: $0.id, score: $0.score, distilled: $0.text, representation: "distilled",
                          originalTokenCount: $0.originalTokenCount, distilledTokenCount: $0.tokenCount,
                          spanHit: $0.spanHit)
                },
                control: distilledDiscrimination(out.discrimination), label: "distilled recall",
                reportsDistillation: true, compressionResults: strategy == .deterministic ? [] : out.compressionResults,
                echoedQuery: a["echo_query"]?.boolValue == true ? a["query"]?.stringValue : nil)
        case .recallTemporal:
            let a = request.arguments; let f = try await filter(a["filter"]?.stringValue)
            let mode = TemporalWindowMode(rawValue: a["window"]?.stringValue ?? "loose")
            let grab = TemporalGrab(rawValue: a["grab"]?.stringValue ?? "pool")
            guard let mode, let grab else { throw AriaV2InvalidArgument(path: "window", message: "Unknown temporal window or grab selector.").jsonRPCError }
            // Checked at decode (AriaV2RecallLensRequest.init); this hands
            // the normalized UTC form down.
            let from = try AriaV2RecallLensRequest.temporalBound(a["from"]?.stringValue, key: "from")
            let to = try AriaV2RecallLensRequest.temporalBound(a["to"]?.stringValue, key: "to")
            let out = try await TemporalRecall.run(kit: kit, handle: handle, query: a["query"]!.stringValue!, filter: a["wing"]?.stringValue.map { .all([f, .inWing($0)]) } ?? f, limit: Int(a["limit"]?.integerValue ?? 20), pool: min(Int(a["pool"]?.integerValue ?? Int64(TemporalRecall.defaultPool)), 500), mode: mode, from: from, to: to, grab: grab, now: now)
            let temporalCapability = out.windows.first.map {
                TemporalCapability(
                    mode: out.mode.rawValue, source: out.windowSource, grab: out.grab.rawValue,
                    from: $0.start, to: $0.end,
                    widenedDays: out.appliedPad == 0 ? nil : out.appliedPad)
            }
            return try await projectedResult(
                out.matches.map { .init(id: $0.id, eventTime: $0.eventTime, spanHit: $0.spanHit) },
                control: .init(temporalCapability: temporalCapability), label: "temporal recall")
        case .recallWalk:
            let a = request.arguments; let f = try await filter(a["filter"]?.stringValue)
            let out = try await WalkRecall.run(kit: kit, handle: handle, query: a["query"]!.stringValue!, filter: a["wing"]?.stringValue.map { .all([f, .inWing($0)]) } ?? f, limit: Int(a["limit"]?.integerValue ?? 20), now: now)
            return try await projectedResult(
                out.matches.map { .init(id: $0.id, score: $0.score, spanHit: $0.spanHit) },
                control: .init(
                    discrimination: discrimination(out.matches.map(\.score)).discrimination,
                    walkStage: out.stage.rawValue, walkStoppedEarly: out.stoppedEarly),
                label: "walk recall", echoedQuery: a["echo_query"]?.boolValue == true ? a["query"]?.stringValue : nil)
        case .recallVague:
            let a = request.arguments; let out = try await kit.vagueRecall(handle, query: a["query"]!.stringValue!, hitLimit: Int(a["limit"]?.integerValue ?? 8), constituentsPerHit: 8, totalConstituents: 32, now: now)
            await AriaV2Withheld.record(out.withheldBySensitivity)
            let inputs = out.vagueHits.map { ProjectedMatch(id: $0.id, tier: "summary") }
                + out.constituents.map { ProjectedMatch(id: $0.id, tier: "original") }
            return try await projectedResult(inputs, label: "vague recall",
                echoedQuery: a["echo_query"]?.boolValue == true ? a["query"]?.stringValue?.trimmingCharacters(in: .whitespacesAndNewlines) : nil)
        default:
            throw AriaV2InvalidArgument(code: "operation_unavailable", path: "tool", message: "A typed lower-kit implementation is not available for \(request.operation.rawValue).").jsonRPCError
        }
    }
}
