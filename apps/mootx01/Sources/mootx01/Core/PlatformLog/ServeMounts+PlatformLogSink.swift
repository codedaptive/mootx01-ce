// ServeMounts+PlatformLogSink.swift
//
// The task-local sink a test binds so skip reporters hand it their platform-log entry
// (`PlatformLogEntry`) in place of OSLog.

#if os(macOS)
extension ServeMounts {
    /// Where skip reporters write their platform-log entry instead of OSLog. Exists for tests,
    /// which bind a recorder so they compare the entry with the stderr line without reading
    /// the system log. Production leaves it nil, and nil selects `platformLog`.
    @TaskLocal static var platformLogSink: (@Sendable (PlatformLogEntry) -> Void)?
}

#endif
