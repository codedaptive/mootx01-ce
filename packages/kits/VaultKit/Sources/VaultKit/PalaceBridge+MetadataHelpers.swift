import Foundation

// PalaceBridge's palace-metadata helpers: room resolution and ISO8601 parsing.
extension PalaceBridge {

    // MARK: - Helpers

    /// Resolve a room string from palace metadata.
    ///
    /// Priority order (mirrors DrawerMapping.makeCaptureFrame):
    /// 1. Explicit `room` frontmatter key.
    /// 2. Wing-stripped path components when the first component matches the wing.
    /// 3. All path components joined with "/".
    /// 4. Hard default "imported" (I-5: non-empty room invariant).
    func resolveRoom(frontmatter: [String: String], wingKey: String?) -> String {
        if let explicit = nonEmpty(frontmatter["room"]) { return explicit }
        let components = ["wing", "hall", "room"].compactMap { k -> String? in
            guard let v = frontmatter[k], !v.isEmpty else { return nil }
            return v
        }
        let wk = wingKey ?? ""
        let contentComponents: [String]
        if !wk.isEmpty, components.first == wk, components.count > 1 {
            contentComponents = Array(components.dropFirst())
        } else {
            contentComponents = components
        }
        if contentComponents.count > 1 { return contentComponents.joined(separator: "/") }
        return contentComponents.first ?? "imported"
    }

    /// Parse a canonical ISO8601 string (output of `canonicalISO8601`) into a `Date`.
    func parseISO8601(_ s: String) -> Date? {
        let fmt = ISO8601DateFormatter()
        fmt.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        if let d = fmt.date(from: s) { return d }
        // Fallback: drop fractional seconds.
        fmt.formatOptions = [.withInternetDateTime]
        return fmt.date(from: s)
    }
}
