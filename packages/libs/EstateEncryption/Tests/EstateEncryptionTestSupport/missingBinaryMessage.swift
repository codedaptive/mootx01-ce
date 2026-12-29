import Foundation

/// The failure text for a convert binary that is not built at `bin`. It names the make target
/// that builds it, so the failure says what to run.
public func missingBinaryMessage(_ bin: URL) -> String {
    "convert binary not built at \(bin.path); run `\(buildTarget)` first; the tests do not build it"
}
