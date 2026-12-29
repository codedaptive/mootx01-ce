// CrossEncoderReport.swift — GeniusLocusKit
//
// Part of the retrieval-time cross-encoder stage; CrossEncoderStage.swift's
// header describes the stage.

import Foundation
import CorpusKit
import LocusKit

/// What the stage did for one recall. Rides `GLKRecallResult.crossEncoder`;
/// nil there means the request carried no directive.
public struct CrossEncoderReport: Sendable, Equatable {
    public enum Status: String, Sendable, Equatable {
        /// The scorer ran and the head's logits fill the cross column.
        case applied
        /// The directive said bypass (or there was nothing to do).
        case bypassed
        /// `apply` was requested and could not run; `reason` says why and the
        /// incoming order stands. `recall.cross_encoder_degraded` is also on
        /// `degradedStages`.
        case degraded
    }

    public let status: Status
    /// Whether the directive asked for `apply`.
    public let requested: Bool
    /// The degrade reason (`CrossEncoderStage.Reason`), or for `bypassed`
    /// and `applied` the directive's own diagnostic code echoed back.
    public let reason: String?
    /// The directive's profile id, whether or not it is packaged.
    public let profileID: String
    /// `CrossEncoderProfile.modelVersion` of the profile that ran, when known.
    public let modelVersion: String?
    /// `PairScorer.backend` of the scorer that ran (`coreai`).
    public let backend: String?
    /// The limits the stage ran under (zero for bypass).
    public let pool: Int
    public let head: Int
    public let spans: Int
    /// Head candidates that received at least one logit.
    public let scored: Int
    /// Whether this recall loaded the model: the first rerank of an estate,
    /// and the first after an idle release. False when the scorer was resident.
    public let coldLoad: Bool
    /// Wall-clock milliseconds of the stage (scorer load excluded), when it ran.
    public let stageMillis: Int?
    /// Strict transcript evidence, present only for `.strictTranscript`.
    public let strictTranscript: StrictTranscriptRerankOutcome?
    /// The recall effort level the limits came from: set when the director
    /// resolved them from the server setting (an apply on a packaged profile,
    /// not strict transcript); nil for bypass and strict transcript.
    public let effort: CrossEncoderEffort?
    /// The candidate pick the pool was taken by, set alongside `effort`.
    public let candidatePick: CrossEncoderCandidatePick?

    public init(
        status: Status, requested: Bool, reason: String?, profileID: String,
        modelVersion: String?, backend: String?, pool: Int, head: Int, spans: Int,
        scored: Int, coldLoad: Bool, stageMillis: Int?,
        strictTranscript: StrictTranscriptRerankOutcome? = nil,
        effort: CrossEncoderEffort? = nil,
        candidatePick: CrossEncoderCandidatePick? = nil
    ) {
        self.status = status
        self.requested = requested
        self.reason = reason
        self.profileID = profileID
        self.modelVersion = modelVersion
        self.backend = backend
        self.pool = pool
        self.head = head
        self.spans = spans
        self.scored = scored
        self.coldLoad = coldLoad
        self.stageMillis = stageMillis
        self.strictTranscript = strictTranscript
        self.effort = effort
        self.candidatePick = candidatePick
    }

    /// This report with the recall setting it ran under.
    func with(effort: CrossEncoderEffort, candidatePick: CrossEncoderCandidatePick) -> CrossEncoderReport {
        CrossEncoderReport(
            status: status, requested: requested, reason: reason, profileID: profileID,
            modelVersion: modelVersion, backend: backend, pool: pool, head: head, spans: spans,
            scored: scored, coldLoad: coldLoad, stageMillis: stageMillis,
            strictTranscript: strictTranscript, effort: effort, candidatePick: candidatePick)
    }

    /// A bypass report for `directive`.
    static func bypassed(_ directive: RerankDirective) -> CrossEncoderReport {
        CrossEncoderReport(
            status: .bypassed, requested: false, reason: directive.reason,
            profileID: directive.profileID, modelVersion: nil, backend: nil,
            pool: 0, head: 0, spans: 0, scored: 0, coldLoad: false, stageMillis: nil)
    }

    /// A degraded report for an `apply` that could not run.
    static func degraded(
        _ directive: RerankDirective, reason: String, limits: CrossEncoderLimits?,
        strictTranscript: StrictTranscriptRerankOutcome? = nil
    ) -> CrossEncoderReport {
        CrossEncoderReport(
            status: .degraded, requested: true, reason: reason,
            profileID: directive.profileID, modelVersion: nil, backend: nil,
            pool: limits?.pool ?? 0, head: limits?.head ?? 0, spans: limits?.spans ?? 0,
            scored: 0, coldLoad: false, stageMillis: nil, strictTranscript: strictTranscript)
    }

    /// The one line the ARIA composer prints for this report. The effort
    /// and the pick are printed only when they differ from low and legacy.
    public var summaryLine: String {
        var parts = ["cross_encoder: \(status.rawValue)", "profile=\(profileID)"]
        if let reason { parts.append("reason=\(reason)") }
        if let backend { parts.append("backend=\(backend)") }
        if let effort, effort != .low { parts.append("effort=\(effort.rawValue)") }
        if let candidatePick, candidatePick != .legacy { parts.append("pick=\(candidatePick.rawValue)") }
        if status == .applied {
            parts.append("pool=\(pool)")
            parts.append("head=\(head)")
            parts.append("scored=\(scored)")
            if coldLoad { parts.append("cold_load") }
            if let stageMillis { parts.append("ms=\(stageMillis)") }
        }
        return parts.joined(separator: " ")
    }
}
