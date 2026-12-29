import Foundation

func proxyIDNumberToken(literal: String) -> String {
    guard literal.contains(where: { ".eE".contains($0) }) else {
        return Int64(literal).map { String($0) } ?? literal
    }
    guard let value = Double(literal) else { return literal }
    return String(format: "%.17g", value)
}
