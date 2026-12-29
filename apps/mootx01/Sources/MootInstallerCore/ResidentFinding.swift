// ResidentFinding.swift
//
// What the estate's `estate.pid` marker says about a resident serving the
// estate, kept as the reason rather than a bare yes/no, so the upgrade can
// tell the operator why it left the daemon running.

import Foundation

public enum ResidentFinding: Equatable, Sendable {
    /// No `estate.pid` in the estate directory.
    case markerAbsent
    /// The marker exists but cannot be read or names no positive pid.
    case markerUnreadable
    /// The marker names a pid but carries no start token, so it cannot be
    /// proven to name its writer (`ResidentMarker.namesLiveResident`).
    case markerWithoutToken(pid: Int32)
    /// The marker's pid is not a live mootx01 process with its start token.
    case notLive(pid: Int32)
    /// A live resident serves the estate.
    case live(pid: Int32)

    /// True only for `.live`.
    public var servesEstate: Bool {
        if case .live = self { return true }
        return false
    }

    /// Classify a marker from what was read: whether the file exists, its
    /// text (nil when unreadable), and the liveness check for a marker that
    /// carries a start token.
    public static func classify(
        fileExists: Bool,
        text: String?,
        isLive: (ResidentMarker) -> Bool
    ) -> ResidentFinding {
        guard fileExists else { return .markerAbsent }
        guard let marker = text.flatMap(ResidentMarker.parse) else { return .markerUnreadable }
        guard marker.startToken != nil else { return .markerWithoutToken(pid: marker.pid) }
        return isLive(marker) ? .live(pid: marker.pid) : .notLive(pid: marker.pid)
    }

    /// The finding for the marker at `pidURL`, with liveness decided by
    /// `ResidentMarker.namesLiveResident`.
    public static func read(pidURL: URL) -> ResidentFinding {
        classify(
            fileExists: FileManager.default.fileExists(atPath: pidURL.path),
            text: try? String(contentsOf: pidURL, encoding: .utf8),
            isLive: { $0.namesLiveResident })
    }

    /// The line the upgrade prints when its quiesce does not stop the daemon
    /// because no resident serves the estate: the marker's finding, then why
    /// the daemon was not stopped. With `heldByUpgrade` the parent upgrade has
    /// already stopped the daemon itself, and the line says so instead. A nil
    /// or `.live` finding carries no marker detail, so it has no finding phrase.
    public static func notServingLine(_ finding: ResidentFinding?, heldByUpgrade: Bool = false) -> String {
        let held = "the upgrade stopped the daemon before placing binaries and restarts it when it finishes"
        guard let phrase = finding?.markerPhrase else {
            return "  resident check: " + (heldByUpgrade ? held : "no live resident serves this estate, so the daemon was not stopped")
        }
        if heldByUpgrade { return "  resident check: \(phrase); \(held)" }
        if case .markerWithoutToken = finding {
            return "  resident check: \(phrase), so it names no live resident; the daemon was not stopped"
        }
        return "  resident check: \(phrase); no resident serves this estate, so the daemon was not stopped"
    }

    /// What the marker says, for every finding but `.live`.
    private var markerPhrase: String? {
        switch self {
        case .live: return nil
        case .markerAbsent: return "estate.pid is absent"
        case .markerUnreadable: return "estate.pid names no pid"
        case .markerWithoutToken(let pid): return "estate.pid names pid \(pid) with no start token"
        case .notLive(let pid):
            return "estate.pid names pid \(pid), which is not a live mootx01 process with the recorded start token"
        }
    }
}
