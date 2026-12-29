import Foundation

/// Locates the setup assistant's localized resources in packaged and standalone builds.
enum SetupStrings {
    /// SwiftPM resource bundle name: "<package>_<target>.bundle".
    static let bundleName = "Mootx01-Setup_Mootx01Setup.bundle"

    /// Returns the first candidate that exists and loads as a bundle, or nil.
    nonisolated static func locate(candidates: [URL?]) -> Bundle? {
        for case let candidate? in candidates {
            if FileManager.default.fileExists(atPath: candidate.path),
               let bundle = Bundle(url: candidate) {
                return bundle
            }
        }
        return nil
    }

    /// Searches the app's Resources first, then beside a standalone executable.
    /// The native SwiftPM accessor fatalErrors if its build-path or bundle-root
    /// probes miss, but build-pkg.sh places the bundle in Contents/Resources.
    /// Falling back to the main bundle lets every string's English default render
    /// even when the resource bundle is absent, without crashing the shipped app.
    static let bundle: Bundle = locate(candidates: [
        Bundle.main.resourceURL?.appendingPathComponent(bundleName, isDirectory: true),
        Bundle.main.bundleURL.appendingPathComponent(bundleName, isDirectory: true),
    ]) ?? Bundle.main
}
