// BenchPaths/laneRoot.swift
//
// The lane root that the Swift bench executables' default output location is
// built from. It lives in a library target (not in each main.swift) so a test can import it:
// top-level executable code cannot be imported by a test target.

import Foundation

/// The lane root (`apps/moot-math-speedtest`) for a source file that sits
/// directly in `swift-bench/Sources/<Target>/`, or nil when the path does not
/// have that shape.
///
/// The root is found by dropping exactly four trailing components (file name,
/// `<Target>`, `Sources`, `swift-bench`). The shape check is what ties the
/// executables to the layout: a caller passing `#file` (module-relative under
/// Swift 6, no directories) or a `main.swift` moved to another depth gets nil
/// instead of a silently wrong output folder.
///
/// - Parameter sourceFile: the caller's `#filePath`.
public func laneRoot(sourceFile: String) -> URL? {
    let parts = URL(fileURLWithPath: sourceFile).pathComponents
    // "/" + at least one lane directory + swift-bench, Sources, <Target>, file.
    guard parts.count >= 6,
          parts[parts.count - 4] == "swift-bench",
          parts[parts.count - 3] == "Sources",
          URL(fileURLWithPath: sourceFile).path.hasPrefix("/")
    else { return nil }
    var root = URL(fileURLWithPath: sourceFile)
    for _ in 0..<4 {
        root = root.deletingLastPathComponent()
    }
    return root
}
