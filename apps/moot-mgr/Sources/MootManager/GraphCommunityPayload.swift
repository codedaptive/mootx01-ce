// GraphCommunityPayload.swift
//
// Codable payload for the moot-mgr loopback HTTP read-API (MOOT_MGR_SPEC §13, Routes).
// Metadata only: no rung/memory content is projected onto a read payload.

import Foundation

/// One community legend entry on the wire: `{id, code, label, size}` (community enrichment).
///
/// Sourced two ways:
/// - **Stored snapshot (live):** the governor's `{id, size, dominantUdcCode}`
///   descriptors are enriched at response assembly: the dominant UDC code is
///   mapped to its FDC heading label (`FDC.label(for:)`, bundled taxonomy —
///   never estate content) and passed through as `code`. The code crosses this
///   surface on the same basis as `/api/lattice`, which already serves raw
///   classification codes to the dashboard: a classification code is derived by
///   a pure function of a pinned public frame, never memory content. The
///   a client may derive the community color from the code's digits (encoding
///   rule: hundreds → hue, tens → shade, ones → brightness).
/// - **Local fallback (structure pending):** derived from the
///   `community.assignment` VizGraph signal, which carries only the community
///   count per estate — so `code`/`label` are nil and `size` is 0 (unknown).
public struct GraphCommunityPayload: Codable, Sendable, Equatable {
    /// Community id. From ARIA this is the Louvain community id matching
    /// `GraphNodePayload.communityId`; in the local fallback it is a running
    /// 0-based legend index (no node memberships exist to match).
    public let id: Int
    /// The community's dominant UDC/FDC classification code (e.g. "657",
    /// "615.85"), or nil when ARIA reports none. The basis of a digit-derived
    /// community color on a client.
    public let code: String?
    /// FDC heading label for the community's dominant UDC code, or nil when
    /// the code is empty, MDCC, or otherwise not in the bundled FDC frame.
    public let label: String?
    /// Member-drawer count, or 0 in the local fallback (count unknown without
    /// ARIA structure).
    public let size: Int
    public let stableKey: String?
    public let x: Double?
    public let y: Double?
    public let z: Double?
    public let foldCount: Int?
    public let representativeIds: [String]?
    public let classificationPurity: Double?

    public init(id: Int, code: String?, label: String?, size: Int,
                stableKey: String? = nil, x: Double? = nil, y: Double? = nil, z: Double? = nil,
                foldCount: Int? = nil, representativeIds: [String]? = nil,
                classificationPurity: Double? = nil) {
        self.id = id
        self.code = code
        self.label = label
        self.size = size
        self.stableKey = stableKey
        self.x = x; self.y = y; self.z = z
        self.foldCount = foldCount
        self.representativeIds = representativeIds
        self.classificationPurity = classificationPurity
    }

    /// Custom encode so `code` and `label` are always present on the wire — an
    /// explicit JSON null when nil (wire contract). Decoding stays synthesized.
    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(id, forKey: .id)
        try c.encode(code, forKey: .code)    // nil → null
        try c.encode(label, forKey: .label)  // nil → null
        try c.encode(size, forKey: .size)
        try c.encodeIfPresent(stableKey, forKey: .stableKey)
        try c.encodeIfPresent(x, forKey: .x)
        try c.encodeIfPresent(y, forKey: .y)
        try c.encodeIfPresent(z, forKey: .z)
        try c.encodeIfPresent(foldCount, forKey: .foldCount)
        try c.encodeIfPresent(representativeIds, forKey: .representativeIds)
        try c.encodeIfPresent(classificationPurity, forKey: .classificationPurity)
    }
}
