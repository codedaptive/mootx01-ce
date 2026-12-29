import Foundation

// MARK: - Mode status line (for moot_estate_status)

extension MootMode {
    /// One-line status entry for the modes section of `moot_estate_status`.
    var statusLine: String {
        if variantNames.isEmpty {
            return "\(rawValue): \(contract)"
        }
        return "\(rawValue) [\(variantNames.joined(separator: "|"))]: \(contract)"
    }
}
