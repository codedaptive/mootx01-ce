// CommunityReviewEngine+Derivation.swift
// The review engine's deterministic derivations: estate fingerprint, IDs, section titles and display subjects.

import Foundation
import CryptoKit
import LocusKit

extension CommunityReviewEngine {

    // MARK: - Estate fingerprint

    /// Compute a stable fingerprint of the active estate drawers.
    ///
    /// Input: active drawer IDs sorted alphabetically, joined by "\n".
    /// Output: "sha256:{32hexchars}:{activeCount}"
    ///
    /// An empty estate produces "sha256:{hash_of_empty_string}:0".
    /// Changing just one drawer ID produces a completely different fingerprint,
    /// so staleness detection is precise.
    public static func estateFingerprint(activeDrawers: [Drawer]) -> String {
        let sortedIDs = activeDrawers.map(\.id).sorted()
        let joined = sortedIDs.joined(separator: "\n")
        let hash = SHA256.hash(data: Data(joined.utf8))
        // The first 16 bytes (32 hex chars) of the digest keep the string compact.
        let hexStr = hash.map { String(format: "%02x", $0) }.joined().prefix(32)
        return "sha256:\(hexStr):\(activeDrawers.count)"
    }

    // MARK: - Deterministic UUID derivation

    /// Derive a deterministic UUID from variadic string components.
    ///
    /// Algorithm: SHA-256(namespaceBytes + inputUTF8) where input is
    /// components joined by "\0". First 16 bytes form the UUID body;
    /// version bits 4-7 of byte 6 = 0x50 (version 5); variant bits 6-7
    /// of byte 8 = 0x80 (RFC 4122).
    ///
    /// This is a UUID v5-like derivation using SHA-256 instead of SHA-1.
    public static func deriveID(_ components: String...) -> UUID {
        let input = components.joined(separator: "\0")
        var hasher = SHA256()
        hasher.update(data: reviewNamespaceBytes)
        hasher.update(data: Data(input.utf8))
        let digest = hasher.finalize()
        var bytes = Array(digest.prefix(16))
        // Set UUID version 5 marker: high nibble of byte 6 = 0x5
        bytes[6] = (bytes[6] & 0x0F) | 0x50
        // Set UUID variant RFC 4122: high two bits of byte 8 = 0b10
        bytes[8] = (bytes[8] & 0x3F) | 0x80
        return UUID(uuid: (
            bytes[0], bytes[1], bytes[2], bytes[3],
            bytes[4], bytes[5], bytes[6], bytes[7],
            bytes[8], bytes[9], bytes[10], bytes[11],
            bytes[12], bytes[13], bytes[14], bytes[15]
        ))
    }

    // MARK: - Helpers

    /// Return the section title for a given review kind.
    static func sectionTitleFor(kind: ReviewKind) -> String {
        switch kind {
        case .morning:   return "First priorities"
        case .endOfDay:  return "Today's items"
        case .weekly:    return "This week's items"
        }
    }

    /// Extract a display subject from a Drawer.
    ///
    /// Uses the drawer's subject field if non-empty; falls back to the
    /// first 60 characters of content (trimmed). This provides a
    /// consistent, human-readable label for review items and actions.
    static func drawerSubject(_ drawer: Drawer) -> String {
        if let subject = drawer.subject, !subject.isEmpty {
            return subject
        }
        // Fallback: content prefix (trimmed to 60 chars).
        let preview = String(drawer.content.prefix(60)).trimmingCharacters(in: .whitespaces)
        return preview.isEmpty ? drawer.id : preview
    }

    /// Normalise a subject string for duplicate-detection comparison.
    ///
    /// NFC + lowercase + whitespace-collapse. Mirrors LocusKit's
    /// Node.normalizeLookupName but applied to subject strings.
    static func normalizeSubject(_ subject: String) -> String {
        subject
            .precomposedStringWithCanonicalMapping  // NFC
            .lowercased()
            .components(separatedBy: .whitespaces)
            .filter { !$0.isEmpty }
            .joined(separator: " ")
    }
}
