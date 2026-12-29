// Over 150 lines: the GeniusLocusKitError enum's cases are one declaration; its description sits in GeniusLocusKitError+description.swift.

import Foundation
import CorpusKit
import FactExtractionKit

/// Errors raised by the GeniusLocusKit composition surface.
///
/// Every kit owns an enum-typed error and never falls
/// back to optionals-plus-logging. Cases span lifecycle, manifest
/// validation, read fan-out, signal scheduling, branch management,
/// and cross-estate federation.
public enum GeniusLocusKitError: Error, Sendable, Equatable, CustomStringConvertible {

    /// Caller passed a manifest that violates the kit's preconditions.
    /// `key` is the offending manifest field (e.g. `"estate_uuid"`,
    /// `"zoom_window"`); `detail` is the human-readable explanation.
    case invalidManifest(key: String, detail: String)

    /// A handle was used after the estate it referenced was closed,
    /// or a handle that was never issued by this kit instance was
    /// passed in. The carried UUID matches the handle's `estateUUID`.
    case estateNotOpen(estateUUID: UUID)

    /// `captureKGFact` was given a non-empty `sourceDrawerID` that names
    /// no drawer in the addressed estate. A fact inherits its source
    /// drawer's sensitivity and provenance, so an unresolvable anchor
    /// would file a fact with default (Normal) sensitivity and silently
    /// disclose material the source drawer restricts. The write fails
    /// instead. An empty `sourceDrawerID` is the sourceless case and is
    /// always accepted.
    case sourceDrawerNotFound(drawerID: String)

    /// An attempt to open an estate whose UUID matches one already in
    /// the registry, or one whose `close` is still running (SPEC C-1). A
    /// duplicate open is almost certainly the same database file being
    /// opened twice: refuse rather than risk shadowing the live entry, or
    /// letting a running close clear the new open's state.
    case duplicateEstate(estateUUID: UUID)

    /// The underlying LocusKit `Estate.open` call failed. The associated
    /// value is the textual description of the underlying error; the
    /// concrete type is hidden because it crosses the GeniusLocusKit
    /// boundary and callers should not depend on LocusKit's internal
    /// error taxonomy through this kit.
    case underlyingEstateFailure(reason: String)

    /// The caller asked for a fan-out region whose `low` exceeds its
    /// `high`. Treated as a programmer error; surfaced explicitly so
    /// tests can distinguish it from an empty-result outcome.
    case invalidLatticeRegion(low: Int, high: Int)

    /// `subscribe`, `unsubscribe`, or `requestFire` referenced a
    /// SignalID that is not currently registered with the addressed
    /// estate's standing-signal scheduler. Raised at the GLK
    /// boundary so callers see a single case across all
    /// signal-handle faults.
    case schedulerSignalNotRegistered(SignalID)

    /// `signalSubscribe`, `signalUnsubscribe`, `signalStatus`, or
    /// `signalRequestFire` was called against an estate handle that
    /// has no scheduler yet. The scheduler is created lazily on
    /// `registerStandingSignal`; calling the read or subscription
    /// surface before any signal is registered raises this so the
    /// programmer sees the ordering fault rather than an empty
    /// response.
    case schedulerNotStarted(estateUUID: UUID)

    /// A `glkPromoteBranch` or `glkMergeDrawers` call referenced a
    /// `BranchHandle` whose `branchID` is not tracked in the kit's
    /// branch registry. This happens when a handle was created outside
    /// the kit or the kit was restarted and in-memory branch state was
    /// lost.
    case branchNotTracked(branchID: BranchID)

    /// A `glkPromoteBranch` or `glkMergeDrawers` call addressed a
    /// destination estate that is not the branch's parent. Promotion
    /// re-captures branch content into the destination; with per-estate
    /// keys a mismatched destination would silently move content across
    /// an estate (and key) boundary. The destination's `estateUUID` must
    /// equal the UUID of the estate the branch was derived from.
    /// `expectedEstateUUID` is the branch's parent; `actualEstateUUID` is
    /// the destination that was passed.
    case invalidPromotionTarget(branchID: BranchID, expectedEstateUUID: UUID, actualEstateUUID: UUID)

    /// A `glkPromoteBranch` or `glkMergeDrawers` call addressed a branch
    /// that is no longer `.active` (already won, merged, or discarded).
    /// Terminal branches are read-only history: promoting a discarded
    /// branch would resurrect content a prior decision rejected — the
    /// migration benchmark relies on this to keep disqualified branches
    /// unpromotable across the stateless MCP boundary (CognitionKit C-5).
    /// `BranchHandle.disqualify(reason:)` refuses a terminal branch with
    /// this case too.
    case branchNotActive(branchID: BranchID, status: BranchStatus)

    /// A `glkPromoteBranch` or `glkMergeDrawers` call addressed an active
    /// branch that carries a disqualification marker. The marker is set by
    /// `BranchHandle.disqualify(reason:)` and cleared only by `discard(now:)`, so
    /// a disqualified branch can only be discarded. `reason` is the text the
    /// marker was set with, so the caller can show why.
    case branchDisqualified(branchID: BranchID, reason: String)

    /// `BranchHandle.disqualify(reason:)` was given an empty or whitespace-only
    /// reason. A disqualification must say why, so the reason needs at least
    /// one non-whitespace character. The branch is left unchanged.
    case emptyDisqualificationReason(branchID: BranchID)

    /// The kit already holds `maxActiveBranches` active branches. Each active
    /// branch retains a full row copy, so admitting more without bound is a
    /// memory-exhaustion vector. Terminal branches free their rows and don't count.
    case activeBranchQuotaExceeded(active: Int, maximum: Int)

    /// A cross-estate federated read was refused because the source
    /// estate holds no valid grant naming the requester as grantee.
    /// This is the substrate-level enforcement of the A-versus-C
    /// refusal (federation disclosure controls,
    /// cookbook I-23): absent a grant, B's content is never disclosed
    /// to A. `reason` distinguishes no-grant from expired/revoked.
    case crossEstateReadRefused(source: UUID, requester: UUID, reason: FederatedReadRefusalReason)

    /// The caller requested a recall lane that is not available in this version.
    ///
    /// Raised when a lane is requested before its required kit is registered
    /// (`corpusOnly` with no corpus registered and `failClosed` throws
    /// `.recallLaneUnavailable(.corpus)`). No code path raises it for `.vector`
    /// or `.matrix`; the `matrix` lane without a registered MatrixTier does
    /// not throw.
    case recallLaneUnavailable(RecallLane)

    /// A verb was called on an estate whose mount state is `.quiesced` or
    /// `.draining` — the estate is in a winding-down state and no new work
    /// is accepted. The caller should wait for the estate to finish existing
    /// work, then reopen or destroy it. The carried UUID is the estate's UUID.
    case estateQuiesced(estateUUID: UUID)

    /// `activateFactExtractor` refused an extractor whose template library
    /// contradicts the template bits this estate has recorded (ADR-037): a
    /// recorded template moved to another bit, or a recorded bit passed to
    /// another template. Nothing was registered or activated.
    case templateLibraryRefused(FactTemplateLibraryError)

    /// `acceptKGFact` or `declineKGFact` named a fact that is not
    /// provisional (contract 2.0.0 C17): a manually filed fact, one already
    /// accepted, or one stored before review existed. Nothing was written.
    case factNotProvisional(factID: String)

    /// `registerCorpus` was given an engine that is not attached with the
    /// `.wholeContent` index unit. GeniusLocusKit's recall keys corpus hits by
    /// Drawer ID, which only that mode guarantees. Nothing was registered; a
    /// corpus already registered for the handle stays registered.
    case corpusModeViolation(mode: CorpusOperatingMode, indexUnit: CorpusIndexUnitPolicy)

    /// The kit's HLC generator refused a stamp: it stands at the top of its
    /// range, (Int64.max, Int32.max), with no representable successor. No stamp
    /// was minted and the generator is unchanged; the write that needed it was
    /// not made.
    case counterExhausted

    /// `recordSensitivityReadUnderGrant` was given a drawer id that is not a
    /// hyphenated UUID (8-4-4-4-12 hex, either case). The read-under-grant
    /// audit entry names its drawer, so an unparseable id cannot be recorded;
    /// nothing was written.
    case malformedDrawerID(drawerID: String)

    /// `enqueueDuty` was given `.retrainBasis`, which only `enqueueRetrainBasis` queues, with
    /// a reason. Nothing was queued.
    case retrainBasisReasonRequired
}
