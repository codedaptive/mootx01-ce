import AriaMCPWire
import Foundation

extension ResultComposer {
    // MARK: - ISO-8601 UTC date formatter

    /// Format a Date as ISO-8601 UTC with seconds precision
    /// (`2026-08-02T12:00:00Z`). Uses civil-from-days arithmetic
    /// (Howard Hinnant algorithm) rather than ISO8601DateFormatter, which
    /// is not Sendable under strict concurrency. The arithmetic path also
    /// keeps the text identical across ports without formatter variance.
    public static func iso8601(_ date: Date) -> String {
        let epoch = Int64(date.timeIntervalSince1970.rounded(.down))
        let days = Int64((Double(epoch) / 86_400).rounded(.down))
        let secsOfDay = epoch - days * 86_400
        let (h, m, s) = (secsOfDay / 3600, (secsOfDay % 3600) / 60, secsOfDay % 60)
        // Howard Hinnant's civil_from_days algorithm.
        let z = days + 719_468
        let era = Int64((Double(z) / 146_097).rounded(.down))
        let doe = z - era * 146_097
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365
        var y = yoe + era * 400
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100)
        let mp = (5 * doy + 2) / 153
        let d = doy - (153 * mp + 2) / 5 + 1
        let mth = mp < 10 ? mp + 3 : mp - 9
        if mth <= 2 { y += 1 }
        return String(format: "%04d-%02d-%02dT%02d:%02d:%02dZ", y, mth, d, h, m, s)
    }
}
