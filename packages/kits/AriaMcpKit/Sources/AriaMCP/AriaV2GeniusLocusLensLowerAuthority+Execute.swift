// AriaV2GeniusLocusLensLowerAuthority+Execute.swift — the lens dispatch `execute(_:context:)` and its
// contradiction fact key.
// Over 150 lines: `execute(_:context:)` is one function whose body is a single switch. Splitting it would
// need new per-case helper functions, a restructure rather than a move, so it stays whole.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import ServingLib
import SubstrateML
import SubstrateTypes

extension AriaV2GeniusLocusLensLowerAuthority {
    public func execute(
        _ request: AriaV2RecallLensRequest,
        context: AriaV2LensLower.Context
    ) async throws -> AriaV2RecallLensOutcome {
        guard request.estateID == nil || request.estateID == context.estateID,
              handle.estateUUID == context.estateID else {
            throw AriaV2LensLower.refusal("The requested estate is not available to this caller.")
        }
        guard AriaV2LensLower.supported.contains(request.operation) else {
            throw AriaV2LensLower.refusal("This typed lower adapter does not support \(request.operation.rawValue).")
        }

        switch request.operation {
        case .lensKeystones:
            let ranked = try await Keystones.run(
                kit: kit, handle: handle, wing: try string(request, "wing"),
                topK: try boundedStringInteger(request, "topK", defaultValue: 5, maximum: 500),
                now: context.now)
            // Dense-row hydration through the sensitivity gate (empty filterChain →
            // BitmapEvaluator.insertDefaults injects sensitivityAtMost(.elevated)).
            // Adjective-gated rows are absent from drawersByID when maximumSensitivity
            // is set; provenance-gated rows (bits 30-35) may be present regardless and
            // are caught by AriaV2RecallLensPrivacy.classify in the row builder. Both
            // axes produce the same sparse key set {id, centrality} (indistinguishability rule).
            // Full hydration so drawer.content is populated — structured hydration
            // returns content == "" (Swift spec §7.3) which would collapse every
            // bestSpan to "-". Both ports load full rows, so both take the same path.
            // The sensitivity gate still applies via BitmapEvaluator on the filterChain.
            let drawersByID: [String: Drawer]
            if await AriaV2Withheld.enabled {
                // Count only ranked topK endpoints presented to hydration. The
                // Locus gate distinguishes sensitivity from every other predicate.
                let counted = try await kit.hydrateWithSensitivityCount(handle,
                    ids: LocusID.spellings(ranked.map(\.id)),
                    frame: context.maximumSensitivity == nil ? RecallFrame(filterChain: []) : context.authorizationFrame,
                    hydrationLevel: .full)
                await AriaV2Withheld.record(counted.withheldBySensitivity)
            }
            if context.maximumSensitivity != nil {
                let admitted = try await kit.getDrawers(in: handle, 
                    ids: LocusID.spellings(ranked.map(\.id)), matchingFrame: context.authorizationFrame,
                    hydrationLevel: .full).admissible
                drawersByID = Self.byLocusKey(admitted)
            } else {
                drawersByID = Self.byLocusKey(try await RecipeTools.structuredDrawersByID(
                    ids: LocusID.spellings(ranked.map(\.id)), kit: kit, handle: handle, hydrationLevel: .full))
            }
            let keystoneOnly = try boolean(request, "keystoneOnly", defaultValue: false)
            let admittedRanked = context.maximumSensitivity == nil ? ranked : ranked.filter {
                drawersByID[LocusID.key($0.id)] != nil
            }
            let projectedRanked = keystoneOnly ? admittedRanked.filter { keystone in
                drawersByID[LocusID.key(keystone.id)]?.hasFeatureFlag(.isKeystone) == true
            } : admittedRanked
            return .init(data: .object(["keystones": .array(projectedRanked.map { keystone in
                let id = keystone.id.lowercased()
                guard let drawer = drawersByID[LocusID.key(keystone.id)] else {
                    // Adjective-gated row: id and centrality only.
                    return .object(["id": .string(id), "centrality": .double(keystone.centrality)])
                }
                // Both the adjective axis (bits 6-11) and the provenance axis (bits 30-35)
                // decide whether dense fields are emitted. Map-absent rows handle the
                // adjective gate above; AriaV2RecallLensPrivacy.classify catches
                // provenance-gated rows here. Both emit the same sparse key set
                // {id, centrality} (indistinguishability rule).
                guard AriaV2RecallLensPrivacy.classify(drawer) == .admissible else {
                    return .object(["id": .string(id), "centrality": .double(keystone.centrality)])
                }
                // Normalize, keep the first sentence and cut bestSpan through the shared ResultComposer helper.
                // The no-subject marker is a wire constant, not a local literal.
                let span = ResultComposer.truncateFirstSentence(drawer.content)
                return .object([
                    "id": .string(id),
                    "centrality": .double(keystone.centrality),
                    "subject": .string(drawer.subject ?? ResultComposer.noSubjectMarker),
                    "bestSpan": .string(span.isEmpty ? "-" : span),
                    "eventTime": .string(ResultComposer.iso8601(drawer.eventTime)),
                ])
            })]), compactText: "Found \(projectedRanked.count) keystones.")

        case .lensConstellation:
            let constellation = try await ConstellationLens.run(
                kit: kit, handle: handle, wing: try string(request, "wing"), now: context.now)
            // The call's start_date / end_date window: the
            // community walk has no frame, so the window is applied at
            // hydration and a member whose event happened outside it leaves
            // its community; an emptied community is dropped.
            let windowFilters = try await AriaV2EventWindow.filters()
            var communities = constellation.communities
            if !windowFilters.isEmpty {
                let inWindow = Self.byLocusKey(try await RecipeTools.structuredDrawersByID(
                    ids: LocusID.spellings(communities.flatMap { $0 }), kit: kit, handle: handle, filterChain: windowFilters))
                communities = communities
                    .map { $0.filter { inWindow[LocusID.key($0)] != nil } }
                    .filter { !$0.isEmpty }
            }
            return .init(data: .object(["communities": .array(communities.map {
                .array($0.map { .string($0.lowercased()) })
            })]), compactText: "Found \(communities.count) communities.")

        case .lensFreeAssociation:
            let walked = try await FreeAssociationLens.run(
                kit: kit, handle: handle, wing: try string(request, "wing"),
                seedDrawerID: try string(request, "seed_memory_id"),
                walkLength: try boundedStringInteger(request, "walkLength", defaultValue: 10_000, maximum: 100_000),
                k: try boundedStringInteger(request, "k", defaultValue: 10, maximum: 500))
            // Every row the AI picks from carries when its event happened:
            // one structured read for the walk's drawers.
            // The read also applies the call's start_date / end_date window:
            // the walk has no frame, so a drawer outside the window is absent
            // from the read and its row is dropped here.
            let windowFilters = try await AriaV2EventWindow.filters()
            let associationDrawers = Self.byLocusKey(try await RecipeTools.structuredDrawersByID(
                ids: LocusID.spellings(walked.map(\.drawerID)), kit: kit, handle: handle, filterChain: windowFilters))
            let associations = windowFilters.isEmpty ? walked : walked.filter {
                associationDrawers[LocusID.key($0.drawerID)] != nil
            }
            return .init(data: .object(["associations": .array(associations.map {
                var row: [String: JSONValue] = ["drawerID": .string($0.drawerID.lowercased()), "activation": .double($0.activation)]
                if let drawer = associationDrawers[LocusID.key($0.drawerID)] {
                    row["eventTime"] = .string(ResultComposer.iso8601(drawer.eventTime))
                }
                return .object(row)
            })]), compactText: "Found \(associations.count) associations.")

        case .lensBias:
            let report = try await Bias.run(
                kit: kit, handle: handle, reference: try reference(request), now: context.now)
            return .init(data: .object([
                "biasedFor": .array(report.biasedFor.map { .object(["label": .string($0.label), "bias": .double($0.bias)]) }),
                "biasedAgainst": .array(report.biasedAgainst.map { .object(["label": .string($0.label), "bias": .double($0.bias)]) }),
                "dismissal": .array(report.dismissal.map { .object(["nodeId": .string($0.nodeId.lowercased()), "rate": .double($0.rate)]) }),
                "learned": .array(report.learned.map { .object([
                    "label": .string($0.label), "strength": .double($0.strength),
                    "endorsements": .integer(Int64($0.endorsements)), "dismissals": .integer(Int64($0.dismissals)),
                ]) }),
            ]), compactText: "Computed bias signals.")

        case .lensCohesion:
            guard request.arguments["dataset_id"] == nil else {
                throw AriaV2LensLower.refusal("Dataset cohesion is not available through this estate lens adapter.")
            }
            let output = try await Contradiction.run(
                kit: kit, handle: handle, frame: context.authorizationFrame, threshold: 1.5,
                now: context.now)
            return .init(data: .object([
                "considered": .integer(Int64(output.considered)),
                "outliers": .array(output.outliers.map { .string($0.lowercased()) }),
            ]), compactText: "Found \(output.outliers.count) cohesion outliers.")

        case .lensContradiction:
            // The v2 projection preserves the existing contradiction lens's two
            // typed signals.  It reads the persisted output of the atomic hunt
            // directly; it never parses a rendered text response.
            // Restrict the population before deriving rows or aggregates. Counts
            // are part of the product, so counting protected rows would disclose
            // their existence even when their contents remain redacted.
            // Endpoint ids within kept (Normal/Elevated) tunnel rows are always
            // emitted — an id is not body-derived content (WITHHELD-ID-ONLY = a).
            let tunnels = (try await kit.allTunnels(in: handle)).filter {
                $0.kind == .contradicts && $0.tombstonedAt == nil
                    && ($0.lifecycle == .active || $0.lifecycle == .proposed)
                    && $0.adjectiveSensitivity.isBulkExportable
            }
            let emittedTunnels = Array(tunnels.prefix(50))
            let tunnelRows = emittedTunnels.map { tunnel -> JSONValue in
                var row: [String: JSONValue] = [
                    "id": .string(tunnel.id),
                    "lifecycle": .string(tunnel.lifecycle == .proposed ? "proposed" : "active"),
                ]
                if let source = tunnel.sourceDrawerId {
                    row["sourceDrawerId"] = .string(source)
                }
                if let target = tunnel.targetDrawerId {
                    row["targetDrawerId"] = .string(target)
                }
                return .object(row)
            }

            // Fact conflicts are likewise derived only from caller-admissible
            // facts, preventing chosen-input probes against protected values.
            let facts = (try await kit.recallKGFacts(handle)).filter {
                $0.adjectiveSensitivity.isBulkExportable
            }
            var factsByKey: [ContradictionFactKey: [KGFact]] = [:]
            for fact in facts {
                let key = ContradictionFactKey(
                    subject: fact.subject.lowercased(), predicate: fact.predicate.lowercased())
                factsByKey[key, default: []].append(fact)
            }
            let conflictingGroups = factsByKey
                .filter { Set($0.value.map { $0.object.lowercased() }).count > 1 }
                .sorted { lhs, rhs in
                    lhs.key.subject == rhs.key.subject
                        ? lhs.key.predicate < rhs.key.predicate
                        : lhs.key.subject < rhs.key.subject
                }
                .prefix(20)
            var factRows: [JSONValue] = []
            factRows.reserveCapacity(conflictingGroups.count)
            for (key, conflictingFacts) in conflictingGroups {
                // The primary sort key rounds filedAt to the nearest millisecond.
                // .rounded() (Swift's .toNearestOrAwayFromZero rule) reproduces
                // what ISO8601DateFormatter with .withFractionalSeconds emits and
                // reads back: the formatter rounds fractional seconds to 3 decimal
                // places, so a Date that passes through SQLite storage loses its
                // sub-millisecond residue via rounding, not via floor. For the
                // in-memory path (InMemoryStorage), the raw Date is retained at
                // full precision; this expression normalises both paths to the
                // same persisted millisecond value.
                //
                // Why not .rounded(.down) (floor)?  floor(-1000.4) is -1001, but
                // the formatter writes the fractional-seconds part of -1.0004 s as
                // 0.9996, which it rounds UP to 1.000, carrying into the next
                // calendar second. The round-trip therefore yields -1000 ms, not
                // -1001. Floor diverges from the persisted value whenever the
                // residue MEASURED AS A FRACTION OF THE ISO SECOND is half a
                // millisecond or more — that is the quantity the formatter rounds.
                // Name the frame, because it is not the frame of the expression
                // below: -1.0004 s has a 0.4 ms residue in signed epoch
                // milliseconds, under half, and floor diverges there anyway. The
                // pre-epoch carry is one instance of the condition, not the whole
                // of it; at a negative instant floor diverges for any nonzero
                // residue at all.
                //
                // EpochMillis.from (SubstrateTypes) is that rounding, as an Int64;
                // it clamps instead of trapping, so no input value can trap. Two
                // facts whose rounded-millisecond keys are equal — because their
                // filedAt values round to the same millisecond, or because they
                // were stored identically — fall through to the UTF-8 byte-order
                // tie-break.
                //
                // The secondary key compares UTF-8 bytes (lexicographicallyPrecedes
                // over .utf8 views), not String `<`: `<` is Unicode-canonical and
                // would order non-ASCII object text differently from the Rust port's
                // String::cmp.
                let sortedFacts = conflictingFacts.sorted { lhs, rhs in
                    let lhsMs = EpochMillis.from(lhs.filedAt)
                    let rhsMs = EpochMillis.from(rhs.filedAt)
                    return lhsMs == rhsMs
                        ? lhs.object.utf8.lexicographicallyPrecedes(rhs.object.utf8)
                        : lhsMs < rhsMs
                }
                var seen = Set<String>()
                var objects: [JSONValue] = []
                for fact in sortedFacts where seen.insert(fact.object.lowercased()).inserted {
                    objects.append(.string(fact.object))
                }
                factRows.append(.object([
                    "subject": .string(key.subject),
                    "predicate": .string(key.predicate),
                    "objects": .array(objects),
                ]))
            }
            let totalContradictions = tunnels.count
            let totalFactGroups = factsByKey
                .filter { Set($0.value.map { $0.object.lowercased() }).count > 1 }
                .count
            let summary = "Found \(totalContradictions) contradiction tunnels "
                + "and \(totalFactGroups) conflicting fact groups."
            return .init(data: .object([
                "contradictsTunnels": .array(tunnelRows),
                "conflictingFacts": .array(factRows),
                "totalContradictionCount": .integer(Int64(totalContradictions)),
                "totalConflictingFactGroupCount": .integer(Int64(totalFactGroups)),
                // The public posture has no visibility into protected rows, so
                // these compatibility fields cannot encode hidden population.
                "withheldContradictionCount": .integer(0),
                "withheldConflictingFactGroupCount": .integer(0),
            ]), compactText: summary)

        case .lensThemeWeather:
            let weather = try await ThemeWeather.run(
                kit: kit, handle: handle, frame: context.authorizationFrame,
                halfLifeSeconds: 604_800, now: context.now)
            return .init(data: .object(["weather": .array(weather.map {
                .object(["category": .string($0.category), "momentum": .double($0.momentum)])
            })]), compactText: "Computed \(weather.count) theme-weather rows.")

        case .lensLatentThemes:
            let themes = try await LatentThemesLens.run(
                kit: kit, handle: handle, frame: context.authorizationFrame, k: 3, now: context.now)
            return .init(data: .object([
                "k": .integer(Int64(themes.k)),
                "loadings": .array(themes.loadings.map {
                    .object(["label": .string($0.label), "dominantTheme": .integer(Int64($0.dominantTheme))])
                }),
            ]), compactText: "Computed \(themes.loadings.count) latent-theme loadings.")

        case .lensDrift:
            let output = try await Drift.run(
                kit: kit, handle: handle, frame: context.authorizationFrame,
                splitAt: try iso8601Date(request, "splitAt"), now: context.now)
            return .init(data: .object([
                "beforeCount": .integer(Int64(output.beforeCount)),
                "afterCount": .integer(Int64(output.afterCount)),
                "drift": .object([
                    "jensenShannon": .double(Double(output.drift.jensenShannon)),
                    "klDivergence": .double(Double(output.drift.klDivergence)),
                ]),
            ]), compactText: "Computed drift across \(output.beforeCount + output.afterCount) memories.")

        case .lensTrustSynthesis:
            let output = try await TrustLens.run(
                kit: kit, handle: handle, frame: frame(request, context: context), now: context.now)
            var countedFrame = frame(request, context: context)
            countedFrame.hydrationLevel = .full
            try await AriaV2Withheld.recall(kit: kit, handle: handle, frame: countedFrame, now: context.now)
            // Dense-row hydration through the sensitivity gate (empty filterChain).
            // Full hydration so drawer.content is populated for bestSpan computation;
            // structured hydration returns content == "" per Swift spec §7.3.
            let trustDrawersByID = Self.byLocusKey(try await RecipeTools.structuredDrawersByID(
                ids: LocusID.spellings(output.rankedIDs), kit: kit, handle: handle, hydrationLevel: .full))
            return .init(
                data: trustData(output, drawersByID: trustDrawersByID),
                compactText: "Synthesized \(output.rankedIDs.count) trust-ranked memories.")

        case .lensPartialCue:
            // Map the mode string to CueMode.  AriaV2RecallLensRequest.init
            // validates the mode enum at decode time; an unknown value never
            // reaches here via the shipped surface.  The switch over a String
            // requires a default arm; the type's single validating initializer
            // makes that arm unreachable today.  Throwing rather than silently
            // defaulting stops a future non-validating construction path from
            // coercing an unknown mode into feelsLike.
            let cueMode: CueMode
            if let rawMode = request.arguments["mode"]?.stringValue {
                switch rawMode {
                case "feelsLike": cueMode = .feelsLike
                case "aboutThis": cueMode = .aboutThis
                case "fromThen":  cueMode = .fromThen
                default:
                    // Unreachable today: every construction site goes through the validating init.
                    throw AriaV2InvalidArgument(
                        path: "mode",
                        message: "Unknown mode '\(AriaV2InvalidArgument.echo(rawMode))'. Valid: feelsLike, aboutThis, fromThen.",
                        allowed: ["feelsLike", "aboutThis", "fromThen"],
                        correction: "Use \"feelsLike\", \"aboutThis\", or \"fromThen\"."
                    ).jsonRPCError
                }
            } else {
                cueMode = .feelsLike
            }
            // The schema normalises anchor_memory_id to lowercase, but a stored
            // drawer.id may use either case: the Swift port stores uppercase UUIDs
            // (Apple native form) and the Rust port lowercase. PartialCueRecall.run
            // compares drawer.id directly, so both spellings are tried. Only
            // AnchorNotInRecalledSetError retries with the other spelling; every
            // other error propagates immediately.
            let canonicalAnchorID = try string(request, "anchor_memory_id")
            let spellings = UUID(uuidString: canonicalAnchorID).map { LocusID.spellings($0) } ?? [canonicalAnchorID]
            let k = positiveInteger(request, "limit", defaultValue: 5)
            // The call's start_date / end_date window rides
            // the authorization frame, so it bounds the recalled set before the
            // cue match, not the rows after it.
            var cueFrame = context.authorizationFrame
            cueFrame.filterChain += try await AriaV2EventWindow.filters()
            var latestAnchorError: AnchorNotInRecalledSetError?
            for spelling in spellings {
                let matches: [CueMatch]
                do {
                    matches = try await PartialCueRecall.run(
                        kit: kit, handle: handle, frame: cueFrame,
                        anchorID: spelling, mode: cueMode, k: k, now: context.now)
                } catch let e as AnchorNotInRecalledSetError {
                    latestAnchorError = e
                    continue
                }
                // partialCueOutcome is outside the retry do-block so only the
                // recall attempt is retried — an AnchorNotInRecalledSetError
                // from envelope construction would be a distinct defect and
                // must propagate, not trigger a second spelling attempt.
                try await AriaV2Withheld.recall(kit: kit, handle: handle, frame: cueFrame, now: context.now)
                return try await partialCueOutcome(matches, frame: cueFrame, context: context)
            }
            throw latestAnchorError ?? AnchorNotInRecalledSetError(anchorID: canonicalAnchorID)

        case .lensAnticipate:
            let predictions = try await Anticipate.run(
                kit: kit, handle: handle, frame: context.authorizationFrame,
                targetOutcome: try targetOutcome(request),
                k: positiveInteger(request, "limit", defaultValue: 5), minObservations: 1,
                now: context.now)
            return .init(data: .object(["actions": .array(predictions.map {
                .object([
                    "action": .integer(Int64($0.action)),
                    "successRate": .double(Double($0.successRate)),
                    "count": .integer(Int64($0.count)),
                ])
            })]), compactText: "Computed \(predictions.count) anticipated actions.")

        case .lensNodeMotion:
            let id = try string(request, "memory_id")
            // Both storage spellings, and the result is keyed by whichever one
            // the estate holds rather than by the spelling the caller sent.
            // Public v2 ids are canonical lowercase while the estate may hold
            // the native uppercase form, so a single-spelling lookup here fails
            // for every id. Both .lensNodeMotion and .lensPartialCue derive the
            // spellings of a UUID via LocusID.spellings (uppercase, then
            // lowercase) so either port's storage form resolves. Refusal is deliberately the
            // same for an unknown id, a tombstoned row and a gated one: a caller must not
            // learn which.
            let spellings = UUID(uuidString: id).map { LocusID.spellings($0) } ?? [id]
            let resolved = try await RecipeTools.structuredDrawersByID(
                ids: spellings, kit: kit, handle: handle,
                filterChain: context.authorizationFrame.filterChain)
            guard let drawer = spellings.compactMap({ resolved[$0] }).first,
                  drawer.tombstonedAt == nil else {
                throw AriaV2LensLower.refusal("The requested memory is unavailable to this caller.")
            }
            let motion = try await NodeMotionLens.run(
                kit: kit, handle: handle, rowID: drawer.id, now: context.now)
            let anomaly = NodeMotionLens.classify(motion: motion)
            var data: [String: JSONValue] = [
                "rowID": .string(motion.rowID.uuidString.lowercased()),
                "volatility": .double(motion.volatility),
                "eventCount": .integer(Int64(motion.eventCount)),
                "anchorTrajectory": .array(motion.anchorTrajectory.map {
                    .integer(Int64(bitPattern: $0))
                }),
                "reanchored": .bool(anomaly.reanchored),
                "anomaly": .string(anomaly.isChurning ? "churning" : (anomaly.reanchored ? "reanchored" : "stable")),
            ]
            if let last = motion.lastEventPhysicalMs { data["lastEventPhysicalMs"] = .integer(last) }
            if let anchor = anomaly.currentAnchor { data["currentAnchor"] = .integer(Int64(bitPattern: anchor)) }
            return .init(data: .object(data), compactText: "Computed node motion.")

        case .lensSuccessors:
            let wing = try string(request, "wing")
            let callerAnchorID = try string(request, "anchor_memory_id")
            let limit = positiveInteger(request, "limit", defaultValue: 5)
            var storedAnchorID = callerAnchorID
            // Resolve identity at the boundary; the recipe retains traversal,
            // ranking and limits. Missing anchors retain caller-text traversal.
            // Sorting picks the same first stored spelling as Rust's typed UUID
            // lookup. This read uses the fixed operational lens refusal;
            // argument validation and recipe errors keep their existing paths.
            do {
                for spelling in LocusID.spellings(callerAnchorID).sorted() {
                    if let drawer = try await kit.getDrawers(in: handle, ids: [spelling], hydrationLevel: .structured).first {
                        storedAnchorID = drawer.id
                        break
                    }
                }
            } catch {
                throw AriaV2LensLower.refusal("The requested lens operation is unavailable in the selected estate.")
            }
            let linked = try await TunnelSuccessor.run(
                kit: kit, handle: handle, wing: wing, anchorID: storedAnchorID, k: limit)
            // Every row the AI picks from carries when its event happened.
            // The read also applies the call's start_date /
            // end_date window: the tunnel walk has no frame, so a drawer outside
            // the window is absent from the read and its row is dropped here.
            let windowFilters = try await AriaV2EventWindow.filters()
            let successorDrawers = Self.byLocusKey(try await RecipeTools.structuredDrawersByID(
                ids: LocusID.spellings(linked.map(\.id)), kit: kit, handle: handle, filterChain: windowFilters))
            let successors = windowFilters.isEmpty ? linked : linked.filter {
                successorDrawers[LocusID.key($0.id)] != nil
            }
            return .init(data: .object(["successors": .array(successors.map {
                var row: [String: JSONValue] = ["id": .string($0.id.lowercased()), "weight": .integer(Int64($0.weight))]
                if let drawer = successorDrawers[LocusID.key($0.id)] {
                    row["eventTime"] = .string(ResultComposer.iso8601(drawer.eventTime))
                }
                return .object(row)
            })]), compactText: "Found \(successors.count) successors.")

        case .lensOverlap:
            let peer = try comparisonHandle(request, context: context)
            // A recall failure of either estate becomes lens_unavailable.
            let overlap: MindOverlap
            do {
                overlap = try await MindOverlapLens.run(
                    kit: kit, handleA: handle, handleB: peer, frame: context.authorizationFrame,
                    now: context.now)
            } catch {
                throw AriaV2LensLower.refusal("The requested lens operation is unavailable in the selected estate.")
            }
            return .init(data: .object([
                "overlap": .double(overlap.overlap),
                "aSufficient": .bool(overlap.aSufficient),
                "bSufficient": .bool(overlap.bSufficient),
            ]), compactText: "Computed estate overlap.")

        case .lensDivergence:
            let peer = try comparisonHandle(request, context: context)
            // Recall and room-name read failures of either estate become lens_unavailable.
            let divergence: EstateDivergence
            do {
                divergence = try await EstateDivergenceLens.run(
                    kit: kit, handleA: handle, handleB: peer, frame: context.authorizationFrame,
                    now: context.now)
            } catch {
                throw AriaV2LensLower.refusal("The requested lens operation is unavailable in the selected estate.")
            }
            return .init(data: .object([
                "aCount": .integer(Int64(divergence.aCount)),
                "bCount": .integer(Int64(divergence.bCount)),
                "divergence": .object([
                    "jensenShannon": .double(Double(divergence.divergence.jensenShannon)),
                    "klDivergence": .double(Double(divergence.divergence.klDivergence)),
                ]),
            ]), compactText: "Computed estate divergence.")

        case .lensAssociations:
            guard request.arguments["dataset_id"] == nil else {
                throw AriaV2LensLower.refusal("Dataset associations require a dataset-store authority.")
            }
            let output = try await AssociationRules().run(
                input: .init(
                    frame: frame(request, context: context),
                    thresholds: .init(minSupport: 0, minConfidence: 0),
                    now: context.now),
                estate: handle, kit: kit)
            return .init(data: associationData(output), compactText: "Found \(output.rules.count) association rules.")

        case .lensConcepts:
            let output = try await FormalConcepts().run(
                input: .init(
                    frame: frame(request, context: context, limitKey: "recall_limit"),
                    miner: .init(
                        minSupport: 1, maxIntentSize: 8,
                        maxConcepts: positiveInteger(request, "limit", defaultValue: 20)),
                    now: context.now),
                estate: handle, kit: kit)
            return .init(data: conceptsData(output), compactText: "Found \(output.concepts.count) concepts.")

        case .lensApriori:
            let output = try await AprioriRules().run(
                input: .init(thresholds: .init(minSupport: 0, minConfidence: 0, minLift: 1, maxK: 3)),
                estate: handle, kit: kit)
            let rules = Array(output.rules.prefix(positiveInteger(request, "limit", defaultValue: 20)))
            return .init(data: aprioriData(rules), compactText: "Found \(rules.count) Apriori rules.")

        case .lensMoment:
            guard request.arguments["comparison_windows"] == nil else {
                throw AriaV2LensLower.refusal("comparison_windows needs a typed date-range decoder.")
            }
            let output = try await Moment.run(
                kit: kit, handle: handle,
                window: try await dateWindow(request, start: "windowStart", end: "windowEnd"),
                comparisonWindows: [], now: context.now)
            return .init(data: .object([
                "windowCount": .integer(Int64(output.windowCount)),
                "ranking": .array(output.result.ranking.map {
                    .object(["hammingDistance": .integer(Int64($0.hammingDistance))])
                }),
            ]), compactText: "Computed moment signature.")

        case .lensRhythm:
            let output = try await Rhythm.run(
                kit: kit, handle: handle,
                bit: try stringInteger(request, "bit", minimum: 0, maximum: 255),
                bucketSeconds: try stringInteger(request, "bucketSeconds", minimum: 1, maximum: 31_536_000),
                bucketCount: try stringInteger(request, "bucketCount", minimum: 1, maximum: 10_000),
                endingAt: try iso8601Date(request, "endingAt"), topK: 3, now: context.now)
            return .init(data: .object([
                "bucketCount": .integer(Int64(output.bucketCount)),
                "periods": .array(output.periods.map {
                    .object([
                        "periodSeconds": .integer(Int64($0.periodSeconds.rounded())),
                        "relativeMagnitude": .double($0.relativeMagnitude),
                    ])
                }),
            ]), compactText: "Computed \(output.periods.count) rhythms.")

        case .lensPrecedence:
            let output = try await Precedence.run(
                kit: kit, handle: handle,
                window: try await dateWindow(request, start: "windowStart", end: "windowEnd"),
                target: .init(fieldPath: try string(request, "targetField"), valueRepr: try string(request, "targetValue")),
                k: 5, now: context.now)
            return .init(data: .object([
                "entryCount": .integer(Int64(output.entryCount)),
                "antecedents": .array(output.antecedents.map {
                    .object([
                        "source": .object([
                            "fieldPath": .string($0.source.fieldPath),
                            "valueRepr": .string($0.source.valueRepr),
                        ]),
                        "lagBucket": .integer(Int64($0.lagBucket)),
                        "count": .integer($0.count),
                    ])
                }),
            ]), compactText: "Found \(output.antecedents.count) precedence antecedents.")

        case .lensComplexity:
            guard request.arguments["dataset_id"] == nil else {
                throw AriaV2LensLower.refusal("Dataset complexity requires a dataset-store authority.")
            }
            let output = try await Complexity.run(
                kit: kit, handle: handle, frame: context.authorizationFrame,
                fieldA: try complexityField(request, "fieldA"),
                fieldB: try optionalComplexityField(request, "fieldB"), now: context.now)
            return .init(data: complexityData(output), compactText: "Computed estate complexity.")

        default:
            throw AriaV2LensLower.refusal("This typed lower adapter does not support \(request.operation.rawValue).")
        }
    }
}

private struct ContradictionFactKey: Hashable {
    let subject: String
    let predicate: String
}
