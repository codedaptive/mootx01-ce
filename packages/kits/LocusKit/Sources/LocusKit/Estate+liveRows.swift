// One function of 210 lines (`liveRows`, 250 with its doc comment): it stays
// whole under the small-files conversion's no-logic-change rule.
import EngramLib
import Foundation
import IntellectusLib
import PersistenceKit
import SubstrateML
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

public extension Estate {
    /// The live (non-tombstoned) rows the per-row evaluator must
    /// consider. This is where fingerprint pruning (§ 7.9.4 step 1)
    /// happens, and where the scan-cost rules apply:
    ///
    /// **No-blob filter pass:** when the filter chain has no content-tier
    /// predicate (`.contentMatches` or a composition containing one),
    /// the corpus scan loads rows at `.structured` hydration — the content
    /// blob column is projected away at the storage tier and never
    /// transferred for the filter step. Bitmap and structured-tier
    /// evaluation have no need for the blob, so this is always safe. Only
    /// when a content predicate is present does the scan fall back to
    /// `.full` so the substring match has the body available.
    ///
    /// If the frame's `hydrationLevel` is `.full` AND the filter pass ran
    /// no-blob, every live candidate is re-fetched at `.full` so the caller
    /// receives the content body. For `.structured` and `.bitmapOnly` callers
    /// the loaded rows are returned directly. A no-blob row's `content = ""`
    /// describes emission, not ordering: the evaluator reads bodies for
    /// event-time ties without filling the returned rows. `.structured` emits
    /// what its load carried; `.bitmapOnly` strips content at emission.
    /// The full-emission re-fetch covers the candidate set, not just rows
    /// admitted by the evaluator. It includes every live row in the walk-back
    /// window. The candidate set is capped at `scanBound` rows only on the
    /// fingerprint-pruning path; the wing-scoped and id-scoped paths load their whole
    /// scope, and the walk-back path keeps every live row of the window it read.
    ///
    /// **Bounded scan:** the scan bound is `max(frame.limit ?? 0,
    /// recallCandidateCap)`. Director-style callers with limit ~20 keep the
    /// 256 floor; explicit large-limit callers (e.g. VaultBridge limit
    /// 10_000_000) get a true full scan so no drawer is silently truncated.
    /// The walk-back path (no fingerprint pruning) reads the newest window of
    /// `scanBound` rows and doubles it until `scanBound` admissible rows are found
    /// or the estate is exhausted, so its candidate set can exceed `scanBound`. The
    /// fingerprint-pruning path applies `prefix(scanBound)` after collection and
    /// never exceeds it. The wing- and id-scoped loads are not bounded this way (see
    /// the scope-first note in `liveRows`).
    ///
    /// The fingerprint-pruning path (`drawersIn`) is already restricted to
    /// surviving rooms before fetching rows; the rooms that survive a prunable
    /// filter are typically a small fraction of the estate.
    internal func liveRows(for frame: RecallFrame, forcedFault: Estate.RecallInternalRead?) async throws -> [Drawer] {
        // Whether the filter chain needs the content body for evaluation.
        // When false the filter pass loads at .structured (no-blob).
        let needsContentForFilter = BitmapEvaluator.chainHasContentPredicate(frame.filterChain)

        // Only .full emission needs a body re-fetch after a no-blob scan.
        // .structured emits what its load carried, including content = ""
        // on no-blob paths; RecallStream strips content for .bitmapOnly.
        // This controls emission, not ordering: the evaluator reads bodies
        // for admitted event-time ties without filling the emitted rows.
        let callerNeedsBlob = frame.hydrationLevel == .full

        // The hydration level for the filter/scan pass:
        //   - If the chain has a content predicate, we need the blob now.
        //   - Otherwise load no-blob (.structured); only .full callers
        //     trigger the emission re-fetch of all live candidates below.
        let scanHydration: HydrationLevel = needsContentForFilter ? .full : .structured

        // Scan bound: respect explicit large-limit callers (e.g. VaultBridge
        // full-estate scans with limit 10_000_000) while keeping a 256-row
        // floor for director-style callers that do not set an explicit limit.
        // An explicit limit above 256 sets the bound instead, so the scan is not cut to 256.
        let scanBound = max(frame.limit ?? 0, Estate.recallCandidateCap)

        var candidates: [Drawer]
        // Scope-first candidate load (spec B-11a): a chain that names a wing
        // reads that wing's drawers (its rooms and chests) as the candidate set,
        // uncapped, because the wing is the scope. The bounded newest-first scan
        // below is estate-wide; applied first, it would hide every drawer outside
        // the newest `scanBound` from a wing-scoped recall on a large estate.
        // The filter chain still runs over the loaded rows.
        // Scope-first candidate load by identity (spec B-11b): a chain that
        // names an id set reads exactly those rows as the candidate set. The
        // bounded newest-first scan below would otherwise have to widen until
        // it met the bound with admitted rows, a full-estate walk for a scope
        // of a few hundred ids on a large estate. The filter chain still runs
        // over the loaded rows, so a wing named beside the id set narrows it.
        if let ids = BitmapEvaluator.idScope(frame.filterChain) {
            do {
                if forcedFault == .liveRows {
                    throw RecallInternalReadFailure(stage: RecallStage.liveRowsReadFailed)
                }
                // The scope was lowercased by `idScope`; the store holds each
                // id in its writer's case. A UUID id is asked for in both
                // spellings (`LocusID.spellings`); any other id is asked for as
                // given and uppercased, so an uppercase non-UUID id still loads.
                let spellings = LocusID.spellings(ids.flatMap { [$0, $0.uppercased()] })
                let loaded = try await store.getDrawers(ids: spellings, hydrationLevel: scanHydration)
                candidates = loaded.filter { $0.tombstonedAt == nil }
            } catch let err as RecallInternalReadFailure {
                throw err
            } catch {
                throw RecallInternalReadFailure(stage: RecallStage.liveRowsReadFailed)
            }
        } else if let scope = BitmapEvaluator.wingScope(frame.filterChain) {
            do {
                if forcedFault == .liveRows {
                    throw RecallInternalReadFailure(stage: RecallStage.liveRowsReadFailed)
                }
                let scoped: [Drawer]
                if let room = scope.room {
                    scoped = try await store.drawersIn(wing: scope.wing, room: room)
                } else {
                    scoped = try await store.drawersIn(wing: scope.wing)
                }
                candidates = scoped.filter { $0.tombstonedAt == nil }
            } catch let err as RecallInternalReadFailure {
                throw err
            } catch {
                throw RecallInternalReadFailure(stage: RecallStage.liveRowsReadFailed)
            }
        } else if BitmapEvaluator.chainHasPrunableFilter(frame.filterChain) {
            // Fingerprint-pruning path: walk surviving rooms and fetch their
            // rows. `drawersIn` already excludes tombstoned rows. Gather every
            // row of the surviving rooms, then apply prefix so this path
            // emits at most scanBound rows.
            // Note: `drawersIn` always loads full hydration (it does not take
            // a hydration parameter); for .full callers this is the correct
            // superset. For .structured and .bitmapOnly callers the blob is
            // loaded unnecessarily but the pruning path is already a small
            // fraction of the estate — the dominant cost is the SQL scan, not
            // the blob transfer on a pruned set.
            // Room-fingerprint enumeration. A failure here means the pruning
            // path cannot decide which rooms survive — surface it as a named
            // stage rather than silently scanning nothing.
            let entries: [(wing: String, room: String, fingerprint: ContainerFingerprint)]
            do {
                if forcedFault == .roomFingerprints {
                    throw RecallInternalReadFailure(stage: RecallStage.roomFingerprintsReadFailed)
                }
                entries = try await containerFP.roomLevelEntries()
            } catch let err as RecallInternalReadFailure {
                throw err
            } catch {
                throw RecallInternalReadFailure(stage: RecallStage.roomFingerprintsReadFailed)
            }
            var wingSurvives: [String: Bool] = [:]
            var rows: [Drawer] = []
            for entry in entries {
                let survivesWing: Bool
                if let cached = wingSurvives[entry.wing] {
                    survivesWing = cached
                } else {
                    let wingFP = try await containerFP.get(
                        wing: entry.wing,
                        room: ContainerFingerprintStore.wingRollupRoom)
                    survivesWing = wingFP.map {
                        BitmapEvaluator.containerSurvives(chain: frame.filterChain, fingerprint: $0)
                    } ?? true
                    wingSurvives[entry.wing] = survivesWing
                }
                guard survivesWing else { continue }
                guard BitmapEvaluator.containerSurvives(
                    chain: frame.filterChain, fingerprint: entry.fingerprint) else { continue }
                // Surviving-room drawer read. A failure here means a room that
                // SHOULD contribute rows silently contributed none — surface it
                // as a named stage instead of returning a short result that
                // looks like a genuine match set.
                do {
                    if forcedFault == .roomDrawerRead {
                        throw RecallInternalReadFailure(stage: RecallStage.roomDrawerReadFailed)
                    }
                    rows.append(contentsOf: try await store.drawersIn(wing: entry.wing, room: entry.room))
                } catch let err as RecallInternalReadFailure {
                    throw err
                } catch {
                    throw RecallInternalReadFailure(stage: RecallStage.roomDrawerReadFailed)
                }
            }
            // Apply bound after collection: this path emits at most scanBound rows.
            candidates = Array(rows.prefix(scanBound))
        } else {
            // No pruning possible: bounded corpus scan.
            // Scan ORDER BY (eventTime DESC, content DESC, id DESC) so the cap
            // retains the NEWEST candidates by event time rather than the
            // oldest. An estate with >256 drawers and a Director-path caller
            // (frame.limit == nil → scanBound = 256) would otherwise exclude
            // every drawer whose event time falls after the 256th-oldest.
            // DESC ordering keeps recent content in the candidate pool.
            // The three-column key gives a deterministic total order: rows
            // with the same eventTime are broken by content (content-stable,
            // identical across builds of the same data), then by id (primary
            // key, TEXT). DrawerStore.allDrawers enforces this order on all
            // backends.
            // Using id (not rowid) makes the tie-break portable to PostgreSQL
            // estates, where rowid is undefined.
            // The RecallDirector downstream ranks by content signal, not
            // insertion order — this scan order affects WHICH drawers reach
            // the ranking step, not HOW they are ranked.
            // Uses scanHydration — no-blob when there is no content predicate.
            // Tombstoned rows are included in the scan, so filter them here.
            // A scan failure is surfaced as the live-rows stage rather than
            // masquerading as a genuine-empty corpus.
            do {
                if forcedFault == .liveRows {
                    throw RecallInternalReadFailure(stage: RecallStage.liveRowsReadFailed)
                }
                // The bound counts ADMISSIBLE rows (spec B-11): the newest
                // window is evaluated against the chain, and while it holds
                // fewer than `scanBound` admissible rows and the store had
                // more to give, the window doubles and is read again. A frame
                // most rows satisfy settles on the first window; a frame few
                // rows satisfy (a time window, a lineage, a room, a lattice
                // anchor) walks back until it has its newest `scanBound`
                // matches or the estate is exhausted; it never stops at a fixed window.
                var window = scanBound
                while true {
                    let rows = try await store.allDrawers(
                        hydrationLevel: scanHydration, limit: window, direction: .descending)
                    let exhausted = rows.count < window
                    let live = rows.filter { $0.tombstonedAt == nil }
                    if exhausted { candidates = live; break }
                    let nodeNames: [String: (wing: String, room: String)]
                    if BitmapEvaluator.chainHasStructuredNameFilter(frame.filterChain) {
                        nodeNames = try await store.resolveNodeNames(
                            parentNodeIds: Array(Set(live.map(\.parentNodeId))))
                    } else {
                        nodeNames = [:]
                    }
                    let admitted = (try? await BitmapEvaluator.admittedCount(
                        frame: frame, drawers: live, store: store, nodeNames: nodeNames)) ?? live.count
                    if admitted >= scanBound { candidates = live; break }
                    window = window.multipliedReportingOverflow(by: 2).partialValue
                }
            } catch let err as RecallInternalReadFailure {
                throw err
            } catch {
                throw RecallInternalReadFailure(stage: RecallStage.liveRowsReadFailed)
            }
        }

        // Hint memories (seeded at provision in AI_Charter_Hint room) are normal
        // drawers — embedded and recallable like any other drawer. No filter here.

        // Re-fetch for .full emission when the filter pass ran no-blob.
        // Other levels keep the loaded rows here: .structured emits held
        // content and .bitmapOnly strips it. Empty emitted content does not
        // determine tie order; the evaluator reads tied bodies separately.
        // The re-fetch covers every live candidate, including the entire
        // live walk-back window, so blob transfer is O(candidates), not O(result).
        if !needsContentForFilter && callerNeedsBlob && !candidates.isEmpty {
            let ids = candidates.map(\.id)
            let hydrated = try await store.getDrawers(ids: ids, hydrationLevel: .full)
            // Re-order to match candidates order (getDrawers returns unspecified order).
            let hydratedById = Dictionary(uniqueKeysWithValues: hydrated.map { ($0.id, $0) })
            candidates = candidates.compactMap { hydratedById[$0.id] }
        }

        return candidates
    }
}
