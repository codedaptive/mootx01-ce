import FactExtractionKit
import Foundation

extension FactFinderPackage {
    /// The package's `level-map.json` when its manifest pins one, checked
    /// against `router`; nil when neither the pin nor the file is there.
    ///
    /// - Throws: `FactLevelMap.refusal` when the file is there without a pin,
    ///   or pinned but unreadable, not matching the pin, or invalid.
    public static func levelMap(directory: URL, pinned: String?, router: FactRouterConfig) throws -> FactLevelMap? {
        let url = directory.appendingPathComponent(levelMapFileName)
        guard let pinned else {
            // An unpinned file is not the package's: refused rather than ignored, so a map dropped beside an
            // installed package never routes unverified and is never silently skipped.
            if FileManager.default.fileExists(atPath: url.path) { throw FactLevelMap.refusal }
            return nil
        }
        guard let data = try? Data(contentsOf: url), SelectorTemplatePackage.sha256(data) == pinned else { throw FactLevelMap.refusal }
        let map = try FactLevelMap(data: data)
        try map.validate(against: router)
        return map
    }

    /// The level map's file name in the package. Rust: `LEVEL_MAP_FILE`.
    public static let levelMapFileName = "level-map.json"

    /// The package's finder loop parameters when its manifest pins them;
    /// nil without a pin, whether or not the file is there.
    static func finderLoop(directory: URL, pinned: String?) throws -> FactFinderLoopParameters? {
        guard let pinned else { return nil }
        guard let data = try? Data(contentsOf: directory.appendingPathComponent(finderLoopFileName)),
              SelectorTemplatePackage.sha256(data) == pinned
        else { throw FactExtractionError.invalidRequest("invalid finder loop parameters") }
        return try FactFinderLoopParameters(data: data)
    }

    /// The finder loop parameters' file name in the package. Rust:
    /// `FINDER_LOOP_FILE`.
    public static let finderLoopFileName = "finder_loop.json"
}
