import Foundation

/// Compare-script selection for the model-free acceptance configuration tests.
struct AcceptanceEnvironment: Sendable {
    /// Nonempty `KGF_ACCEPTANCE_COMPARE`, else the configured lab's script;
    /// nil when neither is configured, the selected path is missing or it is a directory.
    let compareScript: URL?

    /// The skip line for a missing path or a directory; nil for an existing
    /// non-directory path. This check does not require a regular file.
    static func compareSkipLine(compare: URL) -> String? {
        var isDirectory: ObjCBool = false
        if FileManager.default.fileExists(atPath: compare.path, isDirectory: &isDirectory), !isDirectory.boolValue {
            return nil
        }
        return "kgf_acceptance: acceptance_compare.py skipped: no file at \(compare.path) (set KGF_ACCEPTANCE_COMPARE)"
    }

    /// Select the compare script from `environment`, reporting why it is skipped.
    static func read(environment: [String: String]) -> AcceptanceEnvironment {
        func url(_ name: String) -> URL? {
            environment[name].flatMap { $0.isEmpty ? nil : URL(fileURLWithPath: $0).standardizedFileURL }
        }
        // Select before checking existence so an invalid explicit override is
        // reported rather than silently replaced by the lab's script.
        let compare = url("KGF_ACCEPTANCE_COMPARE")
            ?? url("KGF_MODEL_LAB")?.appendingPathComponent("extractor/acceptance_compare.py")
        let skip: String?
        if let compare {
            skip = compareSkipLine(compare: compare)
        } else {
            skip = "kgf_acceptance: acceptance_compare.py skipped: set KGF_ACCEPTANCE_COMPARE or KGF_MODEL_LAB"
        }
        if let skip {
            FileHandle.standardError.write(Data((skip + "\n").utf8))
        }
        return AcceptanceEnvironment(compareScript: skip == nil ? compare : nil)
    }
}
