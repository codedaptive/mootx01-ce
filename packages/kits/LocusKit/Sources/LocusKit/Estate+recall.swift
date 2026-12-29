// One function of 123 lines (`recall`, 169 with its doc comment): it stays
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
    // MARK: - recall


    /// Recall rows matching the filter chain. Per spec § 7.8.1 / § 7.9.
    ///
    /// Fetches the non-tombstoned drawer set (`tombstonedAt == nil`)
    /// from the substrate and hands it to `BitmapEvaluator.evaluate`,
    /// which applies default-filter insertion (§ 7.9.5), bitmap-tier
    /// predicates (§ 7.9.2 / § 7.9.3), structured-tier filters
    /// (§ 7.9.4 step 3), content-tier filters (§ 7.9.4 step 4),
    /// ordering, and historical reconstruction via
    /// `AuditLogFold.projectStateAt` (cookbook § 5.3) when
    /// `frame.asOf` is set; state is keyed on HLC.
    ///
    /// The evaluator's throwable failure modes (substrate errors during
    /// reconstruction), and every internal read in `liveRows`, are SURFACED
    /// as a named stage on `RecallStream.degradedStages` rather than
    /// silently collapsing to an empty result. `recall` is non-throwing per
    /// spec § 7.8.1, so the stream — not a thrown error — is the failure
    /// boundary: a GENUINE-EMPTY estate emits an empty stream with NO
    /// degraded stage, while a FAILED internal read emits an empty stream
    /// WITH the failing stage named, so the two are distinguishable.
    /// Fingerprint pruning
    /// (§ 7.9.4 step 1) runs first: when the chain carries a prunable
    /// filter, `liveRows` drops wings and rooms whose OR fingerprint
    /// cannot satisfy it and fetches rows only from survivors.
    ///
    /// ## Performance: bounded work per recall
    ///
    /// 1. **Scan bound** — `liveRows` uses `max(limit, recallCandidateCap)`
    ///    as the pruning cap and the walk-back admission target. Scoped reads
    ///    load their whole scope; walk-back retains the whole final window.
    ///    An explicit large limit raises the bound for large scans.
    ///
    /// 2. **No-blob load** — `liveRows` loads at `.structured` (content blob
    ///    omitted) when the filter chain has no content-tier predicate. For
    ///    `.full` callers all live candidates are re-fetched with their bodies;
    ///    `.structured` emits the loaded rows and `.bitmapOnly` strips content.
    ///    The evaluator can separately read tied bodies as ordering keys.
    ///
    /// 3. **Opt-in trace writes** — `frame.traceLimit` controls whether trace
    ///    rows are written at all. nil (the default) writes ZERO trace rows,
    ///    eliminating write amplification for internal and VaultBridge-style
    ///    scans. When set, at most `min(traceLimit, filtered.count)` rows are
    ///    traced — the reward sweep cares only about what was returned to the
    ///    caller. One batch insert; never one INSERT per row.
    ///
    /// - Parameter now: the instant the verb stamps on its trace rows.
    func recall(_ frame: RecallFrame, now: Date) async -> RecallStream {
        // The caller's `now` stamps every trace row's recalledAt, so the
        // reward sweep can group rows by recall session.

        // Internal-read failures are SURFACED, not silently swallowed.
        // A failed read produces an empty `rows` for a reason OTHER than
        // "no matches"; recording the named stage here lets the caller
        // (GLK RecallDirector) tell a FAILED recall from a GENUINE-EMPTY
        // estate (spec § 7.8.1). `recall` stays non-throwing: the channel
        // is the stream's `degradedStages`, not a thrown error.
        //
        // Consume the single-use fault seam once at the top so a forced
        // fault drives exactly the targeted read on this call and is
        // cleared for the next.
        let forcedRead = _testForceInternalReadError
        _testForceInternalReadError = nil

        var degradedStages: [String] = []
        let live: [Drawer]
        do {
            live = try await liveRows(for: frame, forcedFault: forcedRead)
        } catch let err as RecallInternalReadFailure {
            // A named internal read inside liveRows failed. Surface its
            // stage; the recall continues with an empty candidate set so
            // the caller still gets a (degraded) stream rather than a throw.
            degradedStages.append(err.stage)
            live = []
        } catch {
            // Any other internal error from liveRows still degrades rather
            // than silently returning a genuine-looking empty. Attribute it
            // to the live-rows read — the only liveRows failure not already
            // named above.
            degradedStages.append(RecallStage.liveRowsReadFailed)
            live = []
        }

        let filtered: [Drawer]
        var withheldBySensitivity = 0
        if degradedStages.isEmpty {
            // Only attempt evaluation when liveRows succeeded; on a failed
            // read `live` is empty and evaluation would just re-confirm empty.
            let forceBitmapEval = forcedRead == .bitmapEval
            do {
                if forceBitmapEval {
                    throw RecallInternalReadFailure(stage: RecallStage.bitmapEvalFailed)
                }
                // Resolve wing/room names for the structured tier when
                // the filter chain contains .inRoom or .inWing predicates.
                // Drawer has no wing/room stored properties; the evaluator looks them up via nodeNames.
                // When no structured name filter is present the default
                // empty dict is correct — the structured tier passes
                // non-name filters (lineageID, time, lattice) without it.
                let nodeNames: [String: (wing: String, room: String)]
                if BitmapEvaluator.chainHasStructuredNameFilter(frame.filterChain) {
                    let parentIds = Set(live.map(\.parentNodeId))
                    nodeNames = try await store.resolveNodeNames(parentNodeIds: Array(parentIds))
                } else {
                    nodeNames = [:]
                }
                let evaluation = try await BitmapEvaluator.evaluateResult(
                    frame: frame, drawers: live, store: store, nodeNames: nodeNames
                )
                filtered = evaluation.rows
                withheldBySensitivity = evaluation.withheldBySensitivity
            } catch {
                // BitmapEvaluator's throwable failure modes (substrate errors
                // during historical reconstruction) DEGRADE rather than masquerade
                // as a genuine-empty result.
                degradedStages.append(RecallStage.bitmapEvalFailed)
                filtered = []
            }
        } else {
            filtered = []
        }

        // Write trace rows only when the caller opts in via frame.traceLimit.
        // nil (the default) writes ZERO rows — internal scans, VaultBridge
        // scans, and any other non-reward caller do not participate in the
        // reward cycle and must not accumulate trace rows.
        //
        // When traceLimit is set, write at most min(traceLimit, filtered.count)
        // rows for the rows surfaced to the caller. The reward source reads
        // `RecallTraceItem.used` (NEURONKIT_SPEC § 9 C-15), set through
        // `markRecallTraceUsed` / `markRecallTracesUsed`, enabling Bradley-Terry
        // to distinguish acted-on rows from ignored ones (cookbook §8.12).
        // One transaction for the batch — never one INSERT per row.
        //
        // FAIL-CLOSED: a trace-write fault does NOT throw and does NOT empty the
        // result — recall stays non-throwing (spec §7.8.1) and the caller still
        // receives its rows. But a DROPPED trace is the reward sweep's missing
        // input, so it is SURFACED as `recall.trace_write_failed` on the same
        // degradedStages channel the internal-read failures use, rather than
        // silently swallowed. Genuine success records nothing.
        if let traceLimit = frame.traceLimit, !filtered.isEmpty {
            let traceItems = filtered.prefix(min(traceLimit, filtered.count)).map { drawer in
                RecallTraceItem(
                    target: drawer.id,
                    recalledAt: now,
                    score: nil,   // ordered-by-capture-time recalls carry no score
                    operationalBitmap: 0)
            }
            do {
                // TEST-ONLY seam: a forced `.traceWrite` fault drives this write
                // to fail without a genuinely-broken store, exercising the
                // surfacing path. No production caller arms it.
                if forcedRead == .traceWrite {
                    throw RecallInternalReadFailure(stage: RecallStage.traceWriteFailed)
                }
                try await store.insertRecallTraces(Array(traceItems), now: now)
            } catch {
                degradedStages.append(RecallStage.traceWriteFailed)
            }
        }

        let pageSize = frame.limit ?? RecallStream.defaultPageSize
        return RecallStream(
            rows: filtered,
            pageSize: pageSize,
            hydrationLevel: frame.hydrationLevel,
            degradedStages: degradedStages,
            withheldBySensitivity: withheldBySensitivity
        )
    }
}
