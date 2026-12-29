// CommunityReviewEngine.swift
// Pure, deterministic review session generator (CORE-05): the type and its fixed ID namespace.
//
// DETERMINISM CONTRACT
// ────────────────────────────────────────────────────────────────────────
// Given the same (kind, drawers, now) inputs, generateSession() always
// produces a byte-identical ReviewSession. No random(), no Date(), no
// UUIDs from UUID(). All IDs are derived via SHA-256 keyed by a fixed
// review namespace.
//
// The canonical vector files (testdata/review-vectors/*.json) hold the exact
// expected sessions for given inputs; any deviation fails the vector test.
//
// ID DERIVATION
// ────────────────────────────────────────────────────────────────────────
// All IDs use reviewDerivedID(): SHA-256(namespaceBytes + inputUTF8),
// first 16 bytes, with UUID version 5 (0x50) and variant 0x80 bits set.
// The namespace is the fixed UUID 4c6f7257-5265-7669-6577-000000000001
// (encodes "LocuRevi" + zeros). Component inputs are joined with "\0"
// (NULL byte) to prevent prefix collisions.
//
// SOURCEESTATESTATE
// ────────────────────────────────────────────────────────────────────────
// Format: "sha256:{32hexchars}:{activeCount}"
// Hash input: active drawer IDs sorted alphabetically, joined by "\n".
// This gives a compact, stable fingerprint for staleness detection.
// An empty estate produces "sha256:{sha256ofempty}:0".
//
// SECTION GENERATION (per kind)
// ────────────────────────────────────────────────────────────────────────
// morning:   ONE section "First priorities" — active drawers sorted by
//            filedAt DESC, then by id ASC for equal timestamps.
//            Limit: min(activeCount, 20) — cap to keep sessions bounded.
//
// endOfDay:  ONE section "Today's items" — same drawers, same ordering.
//
// weekly:    ONE section "This week's items" — same drawers, same ordering.
//
// Kind-specific filtering (today's drawers vs. all-time) is not applied.
//
// ACTIONS
// ────────────────────────────────────────────────────────────────────────
// One action per active drawer (across all sections, deduplicated by
// drawer id). Actions are sorted by drawer id for stable ordering.
// expectedEffect: "Mark '{drawerSubjectOrID}' as reviewed."
// isReversible: true (all review mark actions are reversible).
// reversalAvailable: injected by the coordinator from durable state
//                    (false at initial generation time).
//
// DUPLICATE DETECTION
// ────────────────────────────────────────────────────────────────────────
// Same-subject detection: drawers whose normalised subject (lowercased,
// whitespace-collapsed, NFC) is identical. Groups of 2+.
// Reason: "Records share the same canonical subject."
// Choices: two daemon-owned choices:
//   1. "Keep the newer record and archive the older one."
//   2. "Merge content into the newer record and archive the older one."
//
// Content-identity detection: drawers whose content (trimmed) is byte-identical.
// Reason: "Records have identical content."
// Same two choices as above.
//
// A drawer may appear in at most one duplicate group (first match wins).

import Foundation

/// Pure, deterministic review session generator.
///
/// This type has no stored state. All methods are static. The only inputs
/// are the estate drawers and the explicit `now` timestamp — no Date(),
/// no randomness inside the engine.
public enum CommunityReviewEngine {

    // MARK: - Fixed namespace UUID (do not change; changing it breaks canonical vectors)

    /// Fixed namespace for review-family ID derivation.
    ///
    /// Bytes: 4c 6f 72 57 52 65 76 69 65 77 00 00 00 00 00 01
    /// ("LocuRevi" + "ew" + zeros). Changing this value breaks all
    /// existing canonical vectors.
    static let reviewNamespaceBytes: [UInt8] = [
        0x4c, 0x6f, 0x72, 0x57, 0x52, 0x65, 0x76, 0x69,
        0x65, 0x77, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01,
    ]
}
