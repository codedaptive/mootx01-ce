// ServeMounts+PlatformLogEntry.swift
//
// One platform-log entry a skip report writes (`ServeMounts.reportRuntimeSkipped`), as a test
// sink receives it: its level, its public field and its private field.

#if os(macOS)
extension ServeMounts {
    /// One platform-log entry a skip report wrote, as a test sink receives it: the two texts
    /// the OSLog message carries (S-223 Q3).
    struct PlatformLogEntry: Equatable, Sendable {
        /// The OSLog level of the entry.
        enum Level: Equatable, Sendable {
            /// `Logger.warning`.
            case warning
        }
        /// The entry's level.
        let level: Level
        /// The entry's public field: the skip line with the mount's own paths, then every
        /// path-shaped word, replaced by `[private-path]` (`publicLogText`), so it names no
        /// directory.
        let publicMessage: String
        /// The entry's private field: the skip line, byte for byte, as stderr has it.
        let privateMessage: String
    }
}

#endif
