// scratchURL.swift: fresh scratch file paths inside the running test's directory (see ScratchDirectory.swift).

import Foundation

/// A fresh, unique path `<prefix>-<uuid>.<suffix>` inside the running test's
/// scratch directory. Nothing is created at the path; the caller (or the code
/// under test) does. `suffix` may hold several dot-separated parts, as in
/// `"tar.gz"`.
func scratchURL(_ prefix: String, _ suffix: String) -> URL {
    ScratchDirectory.active
        .appendingPathComponent("\(prefix)-\(UUID().uuidString).\(suffix)")
}
