// EstateReceiptPayload.swift
//
// The receipt of a ready estate (`EstateReceipt` in the Community contract).
// The daemon's `receiptID` is read; `receiptId` is written. Every other key is
// dropped.

/// The ready estate and its receipt id.
struct EstateReceiptPayload: Codable, Equatable, Sendable {
    let estate: EstateSummaryPayload
    let receiptId: String

    private enum WireKeys: String, CodingKey {
        case estate, receiptID
    }

    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: WireKeys.self)
        estate = try container.decode(EstateSummaryPayload.self, forKey: .estate)
        receiptId = try container.decode(String.self, forKey: .receiptID)
    }
}
