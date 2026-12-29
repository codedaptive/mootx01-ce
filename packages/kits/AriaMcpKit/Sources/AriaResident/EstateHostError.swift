// EstateHostError.swift
import Foundation

/// Why a host or a mount composition was refused.
enum EstateHostError: Error, Equatable, Sendable, LocalizedError {
    /// `start()` after `stop()`: a stopped host stays stopped.
    case stopped
    /// Mounts were given under the frozen posture. A frozen serve is read-only
    /// and runs no duty workers, so a mounted estate has nothing to do there.
    case mountsRefusedFrozen
    /// Mounts were given but the serve posture cannot be read (community-only
    /// mode has no tool dispatcher). Mounts fail closed without a posture.
    case mountsRefusedNoPosture
    /// The marker file could not be written. Carries the path only; the
    /// contents are the caller's.
    case markerWriteFailed(path: String)

    var errorDescription: String? {
        switch self {
        case .stopped:
            return "estate host is stopped and cannot start again"
        case .mountsRefusedFrozen:
            return "mounts are refused under the frozen posture"
        case .mountsRefusedNoPosture:
            return "mounts are refused because the serve posture cannot be read"
        case .markerWriteFailed(let path):
            return "estate pid marker could not be written at \(path)"
        }
    }
}
