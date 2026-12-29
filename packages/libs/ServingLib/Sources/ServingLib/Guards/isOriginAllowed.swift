import Foundation
import LoopbackHTTP

public func isOriginAllowed(_ origin: String?) -> Bool {
    guard let origin else { return true }
    let lowered = origin.trimmingCharacters(in: HTTPRequest.headerOWS).lowercased()
    guard !lowered.isEmpty else { return true }
    return loopbackOriginPrefixes.contains { prefix in
        guard lowered.hasPrefix(prefix) else { return false }
        return isValidOriginSuffix(lowered.dropFirst(prefix.count))
    }
}

private let loopbackOriginPrefixes = [
    "http://127.0.0.1",
    "http://localhost",
    "https://127.0.0.1",
    "https://localhost",
    "http://[::1]",
    "https://[::1]",
]

private func isValidOriginSuffix(_ suffix: Substring) -> Bool {
    if suffix.isEmpty { return true }
    guard suffix.first == ":" else { return false }
    let port = suffix.dropFirst()
    return !port.isEmpty && port.utf8.allSatisfy { (0x30...0x39).contains($0) }
}
