import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// TrustLens — provenance-weighted grounding (Lens 6, Grounding & Trust).
/// Recall a set of drawers, rank them by how authoritative their provenance
/// is (source-type trust: canonical/user above derived, confidence as
/// tiebreak), and synthesize the trust-ordered set so the most trustworthy
/// memories ground the context first.
///
/// Layer discipline (SPEC § 7 B-1/B-2): pure sequencing — recall via GLK,
/// the drawer provenance accessors, and NeuronKit `synthesize`. The recipe
/// adds no substrate or NeuronKit surface. Read-only (B-6, I-6).
///
/// Trust signal: `sourceType`, which is settable at capture and varies, and
/// confidence. The `confirmation` tier is ignored. The confirm/mutate verb in
/// LocusKit/GeniusLocusKit is not consulted by `trustRank`.
public enum TrustLens {

    /// Authority score for a source type (higher = more trustworthy).
    /// Canonical and user outrank every other source type. The weights are
    /// a deliberate choice, not a substrate constant.
    private static func trustRank(_ sourceType: SourceType) -> Int {
        switch sourceType {
        case .canonical: return 5
        case .user: return 4
        case .imported: return 3
        case .observed: return 2
        case .derived: return 1
        default: return 0
        }
    }

    /// `true` for the high-trust tier (canonical or user).
    private static func isHighTrust(_ sourceType: SourceType) -> Bool {
        trustRank(sourceType) >= 4
    }

    /// Recall via `frame`, rank by provenance trust, synthesize the
    /// trust-ordered set, and optionally map each drawer's confidence through
    /// a calibration curve for the given model.
    ///
    /// Read-only; a recall failure propagates.
    ///
    /// - Parameters:
    ///   - kit: Open GeniusLocusKit instance.
    ///   - handle: Open estate handle.
    ///   - frame: Recall frame controlling which drawers are fetched.
    ///   - modelID: Stable model identifier used to look up the calibration
    ///     curve (e.g. `"anthropic.claude-opus-4-8"`). When empty (the default)
    ///     or when the estate holds no curve for the model, the output's
    ///     `calibratedConfidences` field is nil and the rest of the output is
    ///     unchanged.
    ///   - now: the caller's instant. Every GLK recall the recipe makes runs at
    ///     it; GLK uses it for the lanes, the fetch window and the trace stamps.
    public static func run(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        frame: LocusKit.RecallFrame,
        modelID: String = "",
        now: Date
    ) async throws -> TrustGroundedOutput {
        try await run(reads: kit, handle: handle, frame: frame, modelID: modelID, now: now)
    }

    static func run(
        reads: some RecipeEstateReads,
        handle: EstateHandle,
        frame: LocusKit.RecallFrame,
        modelID: String = "",
        now: Date
    ) async throws -> TrustGroundedOutput {
        try verifyCapabilities(required: [.synthesize])

        var fullFrame = frame
        fullFrame.hydrationLevel = .full
        let drawers = try await reads.recall(handle, fullFrame, now: now)

        // Trust order: source-type authority desc, confidence desc,
        // id asc (deterministic).
        let ranked = drawers.sorted { a, b in
            let trustA = trustRank(a.sourceType), trustB = trustRank(b.sourceType)
            if trustA != trustB { return trustA > trustB }
            if a.confidence != b.confidence {
                return a.confidence.rawValue > b.confidence.rawValue
            }
            return a.id < b.id
        }

        let highTrustCount = ranked.count { isHighTrust($0.sourceType) }
        let rankedIDs = ranked.map(\.id)

        // Synthesize over the trust-ordered set, presented as one
        // terminal page. Read-only (NeuronKit C-9): no estate write.
        let page = RecallStream.Page(rows: ranked, pageIndex: 0, isLast: true)
        let context = try await ContextSynthesizer.synthesize(from: page, estate: handle)

        // Map each drawer's confidence through the calibration curve for
        // `modelID`. `Confidence.rawValue` spans {0,16,32,48,56}; dividing by
        // 56, the maximum, normalises to [0,1] for the 20-bucket
        // MatrixCalibrationCurve. Nil when modelID is empty or the estate has
        // no history for the model.
        var calibratedConfidences: [CalibratedValue]? = nil
        if !modelID.isEmpty,
           let curve = try await reads.glkCalibrationCurve(for: handle, modelID: modelID) {
            let claimed = ranked.map { Float($0.confidence.rawValue) / 56.0 }
            calibratedConfidences = NeuronKit.calibrate(curve: curve, claimed: claimed)
        }

        return TrustGroundedOutput(
            context: context, rankedIDs: rankedIDs, highTrustCount: highTrustCount,
            calibratedConfidences: calibratedConfidences)
    }
}
