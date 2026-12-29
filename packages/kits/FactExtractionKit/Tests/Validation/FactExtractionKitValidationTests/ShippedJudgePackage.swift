import FactExtractionKitProviders
import FactExtractionKitTestSupport
import Foundation

/// One shipped judge package named by the validation inputs:
/// `MOOT_JUDGE_SHIP_DIR` (the folder holding the package folders),
/// `MOOT_JUDGE_TEST_SET` (the test.jsonl file) and `MOOT_JUDGE_PACKAGES`
/// (which package folders to check, read by `names`).
struct ShippedJudgePackage {
    /// The package folder names the tests run over: `MOOT_JUDGE_PACKAGES`,
    /// comma-separated, each name trimmed and empty entries dropped. When that
    /// leaves no name (unset or empty), it is the int4 pair. The fp16 judges
    /// live in a ship folder of their own, so a run names them here together
    /// with that folder as `MOOT_JUDGE_SHIP_DIR`.
    static let names: [String] = {
        let listed = ProcessInfo.processInfo.environment["MOOT_JUDGE_PACKAGES", default: ""]
            .split(separator: ",")
            .map { $0.trimmingCharacters(in: .whitespaces) }
            .filter { !$0.isEmpty }
        return listed.isEmpty ? ["J-v23-int4-coreai", "J-v30-int4-coreai"] : listed
    }()

    let labDirectory: URL?
    /// The test set file `MOOT_JUDGE_TEST_SET` names.
    let testSetURL: URL
    /// The package, loaded with the manifest's `template_sha256`.
    let package: FactJudgePackage

    /// Loads package `name` from the ship folder.
    ///
    /// - Returns: nil, after printing which variable, when either input is
    ///   unset or empty: the run skips.
    /// - Throws: when the manifest cannot be read or the package does not load.
    static func load(name: String) throws -> ShippedJudgePackage? {
        let environment = ProcessInfo.processInfo.environment
        for variable in ["MOOT_JUDGE_SHIP_DIR", "MOOT_JUDGE_TEST_SET"] where environment[variable, default: ""].isEmpty {
            print("\(name): \(variable) is unset or empty; validation skipped")
            return nil
        }
        struct Manifest: Decodable {
            let templateSHA256: String
            enum CodingKeys: String, CodingKey { case templateSHA256 = "template_sha256" }
        }
        let directory = URL(fileURLWithPath: environment["MOOT_JUDGE_SHIP_DIR", default: ""]).appendingPathComponent(name)
        let manifestURL = directory.appendingPathComponent(FactJudgePackage.manifestName)
        let manifest = try JSONDecoder().decode(Manifest.self, from: Data(contentsOf: manifestURL))
        return ShippedJudgePackage(
            labDirectory: JudgeLabDirectory.url(package: name),
            testSetURL: URL(fileURLWithPath: environment["MOOT_JUDGE_TEST_SET", default: ""]),
            package: try FactJudgePackage(directory: directory, templateSHA256: manifest.templateSHA256))
    }
}
