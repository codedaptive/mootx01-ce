import AriaMCPWire
import Foundation

extension ResultComposer {
    // MARK: - Cap line

    /// Render the cap line appended to an S1 or S2 surface when the result set
    /// is truncated at the given limit. Callers append this line when
    /// `rows.count == limit`; the composer does not append it automatically
    /// because the caller owns the limit policy.
    ///
    /// Format: "listing capped at N — narrow with <arg>"
    public static func renderCapLine(limit: Int, narrowingArg: String) -> String {
        "listing capped at \(limit) — narrow with \(narrowingArg)"
    }
}
