import Foundation

public enum FactReceiptBypass: String, Sendable, Equatable, CaseIterable {
    case on, off

    /// The line logged once for each finder member admitted without a receipt,
    /// the same text in both ports: `model` is the member's directory name,
    /// `chargedBytes` the admission figure (its installed file bytes).
    public static func admissionLine(model: String, chargedBytes: Int64) -> String {
        "mootx01: \(model) admitted without a receipt (fact_extraction.receipt_bypass on), "
            + "charged its installed file bytes: \(chargedBytes)"
    }
}
