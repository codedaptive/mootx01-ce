// LaneFileName.swift
//
// The export file name a transfer route takes from the page. It names one file
// inside the chosen folder, so it may not climb out of it or name a folder.

/// Checks an export file name before any lane call.
enum LaneFileName {
    /// Whether `name` is non-empty, at most 255 UTF-8 bytes (macOS `NAME_MAX`,
    /// one path component), has no "/", "\\" or NUL, and is not "." or "..".
    static func isValid(_ name: String) -> Bool {
        !name.isEmpty && name.utf8.count <= 255 && name != "." && name != ".."
            && !name.utf8.contains { $0 == 0x2F || $0 == 0x5C || $0 == 0 }
    }
}
