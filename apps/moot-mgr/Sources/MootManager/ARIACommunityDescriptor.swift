// ARIACommunityDescriptor.swift
//
// One raw community descriptor on the ARIA_MCP graph wire.


import Foundation

/// One raw community descriptor on the ARIA_MCP graph wire (wire contract):
/// `{id, size, dominantUdcCode}`. A classified dominant UDC code is enriched to
/// an FDC heading label; empty and "000" unclassified sentinels become nulls.
struct ARIACommunityDescriptor: Decodable {
    /// Louvain community id (matches `GraphNodePayload.communityId`).
    let id: Int
    /// Member-drawer count.
    let size: Int
    /// Most frequent classified `udcCode` among the community's member drawers;
    /// "" when none. Optional so descriptors without the key still decode.
    let dominantUdcCode: String?
    let stableKey: String?
    let x: Double?
    let y: Double?
    let z: Double?
    let foldCount: Int?
    let representativeIds: [String]?
    let classificationPurity: Double?

    init(id: Int, size: Int, dominantUdcCode: String?, stableKey: String? = nil,
         x: Double? = nil, y: Double? = nil, z: Double? = nil,
         foldCount: Int? = nil, representativeIds: [String]? = nil,
         classificationPurity: Double? = nil) {
        self.id = id
        self.size = size
        self.dominantUdcCode = dominantUdcCode
        self.stableKey = stableKey
        self.x = x; self.y = y; self.z = z
        self.foldCount = foldCount
        self.representativeIds = representativeIds
        self.classificationPurity = classificationPurity
    }
}
