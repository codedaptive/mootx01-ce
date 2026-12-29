// CommunityCaptureCoordinator.swift
// The actor implementing the two capture-family endpoints (CORE-04): its stored state and init.
//
// ARCHITECTURE
// ─────────────────────────────────────────────────────────────────────
// This actor implements the business logic for:
//   • moot_community_capture_choices  — enumerate destinations + default policy
//   • moot_community_capture          — validate, persist, and return outcome
//
// The coordinator uses the daemon host's one open estate and manages:
//
//   1. Estate access:   CommunityEstateHost supplies GeniusLocusKit and its
//                       open EstateHandle; GLK verbs preserve the one
//                       connection without exposing a raw estate.
//
//   2. Capture records: Successful captures are stored as LocusKit Drawers
//                       in the destination room (wing derived from the
//                       destinationID "wing/room" format). The drawer id
//                       becomes the recordID returned to the caller.
//
//   3. Request ledger:  CORE-04 requires durable idempotency — an exact
//                       requestID retry must return the original receipt
//                       even across daemon restarts. The ledger is persisted
//                       as capture-ledger.json in the layout directory.
//                       Format: { "<requestID>": { "recordID": "...", "policy": {...} } }
//                       Written atomically (write to .tmp, then rename) so a
//                       crash mid-write never corrupts the ledger.
//
// FAIL-CLOSED RULES (CORE-04)
// ─────────────────────────────────────────────────────────────────────
// • Unknown/stale destination → refused(destination, destination-stale or destination-forbidden)
// • sensitivity unknown value → refused(sensitivity, capture-content-invalid) [already caught at parse]
// • lanEligible=true with exportEligible=false → refused(lan-eligibility, privacy-escalation)
// • export/LAN flags cannot weaken a sensitivity restriction (secret→no export/LAN)
// • Empty content → refused(content, capture-content-invalid)
// • Estate open failure → failed(unexpected-failure) without raw error details
//
// DESTINATION ID FORMAT
// ─────────────────────────────────────────────────────────────────────
// Destination ids are "wing/room" using the NORMALIZED lookup names
// (Node.normalizeLookupName: NFC + casefold + whitespace-collapse).
// The display names (for title/detail) come from the node display_name column.
//
// Example: wing displayName="Personal", room displayName="capture"
//   → id = "personal/capture"
//   → title = "Personal capture"  (wing title-cased + " " + room displayName)
//   → detail = "Personal"          (wing displayName, context for the room)

import Foundation

/// Implements the capture-family endpoints for the community 1.1 contract.
///
/// Construct one instance per daemon and inject it into `CommunityContractDispatch`.
/// In production the layout URL is `~/Library/Application Support/MOOTx01/`; tests
/// use a per-test temp directory.
///
/// The actor is safe to share across concurrent tool calls — actor isolation
/// serializes all mutable state (estate connection, ledger file).
public actor CommunityCaptureCoordinator: Sendable {

    // MARK: - Properties

    /// The daemon's shared estate host: the catalog record it names and the
    /// one open every coordinator shares.
    let host: CommunityEstateHost

    /// The daemon's state directory — parent of the ledger sidecar.
    public let layoutURL: URL

    // Derived paths: computed on access, never stored, because paths are not state.
    var estateURL: URL { host.record.databaseURL }
    var ledgerURL: URL { layoutURL.appendingPathComponent("capture-ledger.json") }

    // MARK: - Init

    /// Construct a coordinator over the daemon's shared estate host.
    ///
    /// - Parameters:
    ///   - host: The estate host; its record names the estate and its open is
    ///     the one every coordinator shares.
    ///   - layoutURL: The daemon's state directory, which contains (or will
    ///     contain) `capture-ledger.json`. Must already exist.
    public init(host: CommunityEstateHost, layoutURL: URL) {
        self.host = host
        self.layoutURL = layoutURL
    }
}
