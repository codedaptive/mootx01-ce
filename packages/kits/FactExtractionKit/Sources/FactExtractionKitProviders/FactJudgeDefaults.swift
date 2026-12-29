import CryptoKit
import FactExtractionKit
import Foundation
import ModelRuntimeKit

/// The judge manifest's optional defaults: `default_switch`
/// (`on` or `off`), the judge stage's state when the estate setting
/// `fact_extraction.judge` is absent, and `default_cut` (a number in 0...1),
/// the confidence floor the judge's scores are cut at while the estate's
/// `fact_confidence_floor` is unset. Absent fields leave the stage off and
/// the floor at its default. Rust: `FactJudgeDefaults`.
public struct FactJudgeDefaults: Sendable, Equatable {
    /// `default_switch`: the stage's state when `fact_extraction.judge` is
    /// absent; nil when the manifest declares none (the stage is then off).
    public let judgeSwitch: FactJudgeSwitch?
    /// `default_cut`: the floor while the estate's floor is unset and the
    /// stage runs; nil when the manifest declares none.
    public let cut: Double?

    public init(judgeSwitch: FactJudgeSwitch? = nil, cut: Double? = nil) {
        self.judgeSwitch = judgeSwitch; self.cut = cut
    }

    /// The defaults a judge package's manifest declares, read without
    /// validating the rest of the package (the activation reads them to
    /// settle the switch before it loads the package; the load validates
    /// them again).
    ///
    /// - Throws: `FactExtractionError.invalidRequest` with Rust's texts:
    ///   "judge manifest is unreadable", "judge manifest is invalid" (not a
    ///   JSON object, or a key repeated), "judge manifest default_switch must be on or off",
    ///   "judge manifest default_cut must be a number from 0 to 1".
    public static func declared(directory: URL) throws -> FactJudgeDefaults {
        guard let bytes = try? Data(contentsOf: directory.appendingPathComponent(FactJudgePackage.manifestName)) else {
            throw FactExtractionError.invalidRequest("judge manifest is unreadable")
        }
        return try fromManifest(bytes)
    }

    static func fromManifest(_ bytes: Data) throws -> FactJudgeDefaults {
        // A repeated key would read as its first value here and its last in Rust, so the two ports would
        // run different switches; both refuse it (`FactJSONKeys`).
        guard FactJSONKeys.wellFormed(bytes), let root = (try? JSONSerialization.jsonObject(with: bytes)) as? [String: Any],
              !FactJSONKeys.hasDuplicate(bytes) else {
            throw FactExtractionError.invalidRequest("judge manifest is invalid")
        }
        var judgeSwitch: FactJudgeSwitch?
        if let raw = root["default_switch"] {
            guard let name = raw as? String, let value = FactJudgeSwitch(rawValue: name) else {
                throw FactExtractionError.invalidRequest("judge manifest default_switch must be on or off")
            }
            judgeSwitch = value
        }
        var cut: Double?
        if let raw = root["default_cut"] {
            // A JSON number only: Foundation hands `true` over as an NSNumber, so the Bool type is refused. The
            // value itself is read by `JSONDecoder`, which rounds correctly as serde_json does;
            // `NSNumber.doubleValue` from `JSONSerialization` misrounds some long literals by one ulp.
            struct Cut: Decodable { let default_cut: Double }
            guard let number = raw as? NSNumber, CFGetTypeID(number) != CFBooleanGetTypeID(),
                  let decoded = try? JSONDecoder().decode(Cut.self, from: bytes).default_cut,
                  decoded.isFinite, (0...1).contains(decoded) else {
                throw FactExtractionError.invalidRequest("judge manifest default_cut must be a number from 0 to 1")
            }
            // `+ 0.0` turns -0 into 0, as Rust does, so both ports print and compare one value.
            cut = decoded + 0.0
        }
        return FactJudgeDefaults(judgeSwitch: judgeSwitch, cut: cut)
    }
}
