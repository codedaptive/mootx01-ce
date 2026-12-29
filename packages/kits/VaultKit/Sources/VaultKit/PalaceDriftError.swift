import Foundation

/// Error surfaced when the tools/list payload itself cannot be read.
public enum PalaceDriftError: Error, Sendable, Equatable {
    case unreadableToolsList
}
