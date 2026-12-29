import Foundation

enum BackupBeside {
    static func copy(_ url: URL, marker: String, now: Date = Date()) throws -> URL? {
        guard FileManager.default.fileExists(atPath: url.path) else { return nil }
        let target = url.deletingLastPathComponent()
            .appendingPathComponent("\(url.lastPathComponent).\(marker)-\(stamp(now))")
        guard !FileManager.default.fileExists(atPath: target.path) else { return target }
        try FileManager.default.copyItem(at: url, to: target)
        return target
    }

    static func stamp(_ date: Date) -> String {
        let formatter = DateFormatter()
        formatter.dateFormat = "yyyyMMdd-HHmmss"
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.timeZone = TimeZone(identifier: "UTC")
        return formatter.string(from: date)
    }
}
