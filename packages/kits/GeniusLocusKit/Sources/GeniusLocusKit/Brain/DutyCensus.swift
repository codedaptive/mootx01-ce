// DutyCensus.swift — the estate's duty debt, counted only when something that
// can change it was written.
//
// A full per-tick census is costly on large estates: the chest re-bin census
// counts every drawer in every chest, the subject census counts every drawer,
// and the fact-extraction census folds every source. The census here is
// incremental: it only recounts a duty when a write that can change it has
// arrived since the last count.
//
// The census is incremental. Per open estate it keeps the audit cursor it
// last folded, the set of duty kinds whose count may have changed, and the
// last count per kind. `dutyDebt` first folds the audit events written since
// the cursor:
//
//   - a verb that only flips a flag marks dirty the duties that flag feeds:
//     `setSubject` and `subjectRefused` feed the subject backfill;
//     `encodeComplete` and `reindexComplete` are the encode lane's own
//     bookkeeping and feed no duty;
//   - any other verb (a capture, a content write, a tombstone, a re-bin, an
//     expunge, every `RowVerb`) is a structural write and marks every duty
//     dirty.
//
// A duty's own batch marks that duty dirty itself (`dutyBatchRan`; the
// scope-list duties below settle their count instead, and a span-encode
// batch that paid a full encoder batch subtracts what it paid,
// `dutyBatchPaid`, since a full batch means debt remains): a batch's
// writes are bitmap updates the audit log does not carry (the span bit, the
// subject columns, the facts bits, the sweep's checkpoint rows), and the
// drain's "remaining" after a batch must be a fresh count. A clean kind
// answers from its last count; a dirty kind is counted again and cached.
//
// The cursor starts at the caller's `now` on the first census of an open
// (the last instant of the previous millisecond, so a write stamped in the
// same millisecond as the census is not lost), and everything is dirty at
// that point, so the first answer is a full count and an estate with a long
// audit history is never folded from its first event. The fold is bounded
// (`auditFold` events per page, `maxFolds` pages per call); a burst longer
// than that marks everything dirty and moves the cursor to the last event
// read, so a write is never skipped, only counted a call later.
//
// Every answer `dutyDebt` gives is also kept as a reading (the count and the
// instant it was given). The drain status reads the readings of the three
// derived-signal duties that scan the estate per wing or per room (the wing
// lexicon, the room topics, the lattice score) instead of taking those counts
// itself, since a status call would otherwise load every wing's and room's
// cohort. A handle the queue has not counted yet has no reading and its
// lanes say so.

import Foundation
import LocusKit
import SubstrateTypes

/// The census state of one open estate.
struct DutyCensus: Sendable {
    /// The last audit event folded; nil until the first census of this open.
    var cursor: HLC?
    /// Duties whose count may have changed since it was last taken.
    var dirty: Set<DutyKind> = Set(DutyKind.allCases)
    /// The last count taken per duty.
    var counts: [DutyKind: Int] = [:]
    /// The last answer `dutyDebt` gave per duty and when, whether counted
    /// fresh, answered from `counts`, or zero for an absent prerequisite.
    var readings: [DutyKind: DutyCensusReading] = [:]
    /// The scopes behind the last fresh count of a scope-list duty (room ids
    /// for the room topics, wing ids for the wing lexicon, wing and room
    /// joined by U+001F for the chest re-bin), in the order the batch works
    /// them. Its length is the duty's count.
    var owedScopes: [DutyKind: [String]] = [:]
    /// Owed scopes whose build was refused since that count: still owed, not
    /// attempted again until the duty is counted fresh.
    var refusedScopes: [DutyKind: Set<String>] = [:]
    var wingLexiconHolds: [String: WingLexiconHold] = [:]
    var calm: [DutyKind: DutyCalm] = [:]
    var queuedAt: [DutyKind: Date] = [:]
    var spanLaneDebt: SpanLaneDebt?

    func heldCount(_ kind: DutyKind) -> Int {
        counts[kind] ?? readings[kind]?.count ?? 0
    }

    func heldWingLexiconRefusals(budget: Int) -> Int {
        (owedScopes[.wingLexicon] ?? []).filter { wingLexiconHolds[$0]?.budget == budget }.count
    }

    /// The audit verb of a new drawer row.
    static let captureVerb = "capture"
    /// Audit events read per page of a fold.
    static let auditFold = 512
    /// Pages folded per census call before the fold gives up for this call.
    static let maxFolds = 4

    /// The duties an audit verb can change. Flag-only verbs name their duty;
    /// every other verb is structural and names them all.
    static func dutiesTouched(by verb: String) -> Set<DutyKind> {
        switch verb {
        case "setSubject", "subjectRefused":
            return [.subjectBackfill]
        case LocusKit.DrawerStore.encodeCompleteVerb, "reindexComplete":
            return []
        default:
            return Set(DutyKind.allCases)
        }
    }
}
