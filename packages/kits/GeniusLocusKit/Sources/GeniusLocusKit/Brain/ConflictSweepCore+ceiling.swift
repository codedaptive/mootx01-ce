import Foundation
import LocusKit
import SubstrateML

extension ConflictSweepCore {

    /// The finding's redaction ceiling: the MAX over four inputs — each
    /// endpoint's own KGFact sensitivity and each endpoint's source
    /// drawer sensitivity. The two axes are independent; a pair
    /// discloses through whichever of them is the more sensitive.
    static func ceiling(
        _ pair: (a: ConflictSignature, b: ConflictSignature),
        _ sensitivityRawBySourceDrawer: [String: Int],
        _ sensitivityRawByEvidenceLocator: [String: Int]
    ) -> Int {
        // Fail closed. ANY of the four inputs that cannot be resolved
        // counts as the MAXIMUM tier, never as `.normal`: a hydration
        // gap — or a signature carrying no evidence locator — is not
        // evidence of low sensitivity, and the Elevated ceiling the
        // proposal loop enforces (`proposeConflictTunnels`) must not be
        // passable by a failed lookup.
        //
        // `.secret` — a real tier — rather than a sentinel like
        // `Int.max`, because this field is documented as a raw
        // `AdjectiveSensitivity` value and decoding coerces beyond-spec
        // raws back to `.normal`. Parking an out-of-range value here
        // would re-open the fail-open hole for any future caller that
        // decodes before comparing.
        let unresolved = AdjectiveSensitivity.secret.rawValue
        // Both fallbacks inside `factRaw` are defensive and unreachable
        // through `run`: every signature in the index came from
        // `ConflictProjector.project`, which always sets a locator, and
        // the map was built from the same `facts` those signatures were
        // projected from, so the lookup cannot miss. They are kept rather
        // than pruned as dead code because `ConflictSignature` publishes
        // `evidenceLocator` as optional for future extractor-sourced
        // signatures — the day one of those arrives this must redact, not
        // resolve to `.normal`. Reaching them from a test would mean
        // widening this API for the test's benefit alone.
        func factRaw(_ signature: ConflictSignature) -> Int {
            guard let locator = signature.evidenceLocator else { return unresolved }
            return sensitivityRawByEvidenceLocator[locator] ?? unresolved
        }
        return max(
            max(factRaw(pair.a), factRaw(pair.b)),
            max(sensitivityRawBySourceDrawer[pair.a.sourceDrawerID] ?? unresolved,
                sensitivityRawBySourceDrawer[pair.b.sourceDrawerID] ?? unresolved))
    }
}
