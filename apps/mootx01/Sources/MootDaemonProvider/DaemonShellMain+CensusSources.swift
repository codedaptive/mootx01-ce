import Foundation
import MootProductIdentity

extension DaemonShellMain {

    /// The four legacy candidate classes and their KNOWN default locations,
    /// derived from the process's own home directory — never from argv, an
    /// envelope, or any foreign input (path is never authority; these are the
    /// contract locations the census CONTRACT enumerates).
    static func legacyCandidateLocations(home: URL) -> [(EstateCandidateClass, URL)] {
        let support = home
            .appendingPathComponent("Library", isDirectory: true)
            .appendingPathComponent("Application Support", isDirectory: true)
        return [
            // Sandboxed Pro app-local default, inside the Pro container.
            (.sandboxedPro, home
                .appendingPathComponent("Library", isDirectory: true)
                .appendingPathComponent("Containers", isDirectory: true)
                .appendingPathComponent(MootProductIdentity.Apple.BundleIdentifiers.macOSApp, isDirectory: true)
                .appendingPathComponent("Data", isDirectory: true)
                .appendingPathComponent("Library", isDirectory: true)
                .appendingPathComponent("Application Support", isDirectory: true)
                .appendingPathComponent("mootx01", isDirectory: true)
                .appendingPathComponent("mootx01.sqlite", isDirectory: false)),
            // Unsandboxed Community default.
            (.community, support
                .appendingPathComponent("mootx01", isDirectory: true)
                .appendingPathComponent("mootx01.sqlite", isDirectory: false)),
            // Swift CLI legacy default.
            (.swiftCE, support
                .appendingPathComponent(MootProductIdentity.Storage.applicationSupportFolder, isDirectory: true)
                .appendingPathComponent("estate.sqlite", isDirectory: false)),
            // Rust CLI legacy default: `ai.mootx01.ce/databases/default`.
            (.rustCE, support
                .appendingPathComponent("ai.mootx01.ce", isDirectory: true)
                .appendingPathComponent("databases", isDirectory: true)
                .appendingPathComponent("default", isDirectory: true)
                .appendingPathComponent("estate.sqlite", isDirectory: false)),
        ]
    }

    /// Named sibling estates (`databases/<name>`, name != default) under one
    /// data directory. Names only — reported, never candidates.
    static func siblingNames(dataDirectory: URL) -> [String] {
        let databases = dataDirectory.appendingPathComponent("databases", isDirectory: true)
        let entries = (try? FileManager.default.contentsOfDirectory(atPath: databases.path)) ?? []
        return entries.filter { $0 != "default" && !$0.hasPrefix(".") }.sorted()
    }

    /// One candidate's report entry: class label, posture classifications,
    /// byte count, and digest — NEVER a path.
    static func reportEntry(for record: CensusCandidateRecord) -> [String: Any] {
        var entry: [String: Any] = ["class": record.candidateClass.rawValue]
        switch record.main {
        case .absent:
            entry["main"] = "absent"
        case .present(let bytes, _, _, _, let digest):
            entry["main"] = "present"
            entry["bytes"] = NSNumber(value: bytes)
            entry["digest"] = digest
        }
        switch record.wal {
        case .absent: entry["wal"] = "absent"
        case .present(let bytes):
            entry["wal"] = "present"
            entry["walBytes"] = NSNumber(value: bytes)
        }
        entry["encryption"] = record.encryption.rawValue
        entry["receiptCoverage"] = record.receiptCoverage.rawValue
        return entry
    }
}
