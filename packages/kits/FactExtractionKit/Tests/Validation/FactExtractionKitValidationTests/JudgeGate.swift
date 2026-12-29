import FactExtractionKit
import FactExtractionKitProviders
import FactExtractionKitTestSupport
import Foundation
import ModelRuntimeKit

/// The cheap first check of a package: every case in its
/// `reference_vectors.json` (`cases` then `extra_cases`) scored by the
/// package's judge. A case with `p_true` must judge `.local` within 0.01 of it
/// (S-578 item 2); the `over_limit` case must be refused for its claim's
/// length; any other case fails. It also proves the claim-to-candidate wiring
/// the accuracy run uses.
enum JudgeGate {
    struct Case: Decodable {
        let rowID: String, text: String, claim: String
        let overLimit: Bool
        let pTrue: Double?
        enum CodingKeys: String, CodingKey { case rowID = "row_id", text, claim, overLimit = "over_limit", pTrue = "p_true" }

        /// `over_limit` is optional in the vectors and false when absent.
        init(from decoder: Decoder) throws {
            let container = try decoder.container(keyedBy: CodingKeys.self)
            rowID = try container.decode(String.self, forKey: .rowID)
            text = try container.decode(String.self, forKey: .text)
            claim = try container.decode(String.self, forKey: .claim)
            overLimit = try container.decodeIfPresent(Bool.self, forKey: .overLimit) ?? false
            pTrue = try container.decodeIfPresent(Double.self, forKey: .pTrue)
        }
    }
    struct Vectors: Decodable {
        let cases: [Case], extraCases: [Case]
        enum CodingKeys: String, CodingKey { case cases, extraCases = "extra_cases" }
    }

    static let overLimitPrefix = "cross-encoder judge: claim is "
    static let overLimitSuffix = " tokens with the pair's specials, leaving no premise token in the package's max_tokens 512"

    /// Runs the gate and returns the "cross-encoder judge" placement read right
    /// after the package's first scored call (nil when none was recorded).
    ///
    /// - Throws: `JudgeValidationFailure` naming the package and every failed case.
    static func run(_ package: FactJudgePackage, labDirectory: URL, name: String) async throws -> ModelPlacement? {
        let url = labDirectory.appendingPathComponent("reference_vectors.json")
        let vectors = try JSONDecoder().decode(Vectors.self, from: Data(contentsOf: url))
        var failures: [String] = []
        var placement: ModelPlacement?
        var scored = false
        for row in vectors.cases + vectors.extraCases {
            if let expected = row.pTrue {
                if let failure = await scoredFailure(package, row, expected: expected) { failures.append(failure) }
                if !scored {
                    scored = true
                    placement = ModelPlacements.shared.all().first { $0.model == "cross-encoder judge" }
                }
            } else if row.overLimit {
                if let failure = await refusalFailure(package, row) { failures.append(failure) }
            } else {
                failures.append("\(row.rowID): no p_true and not over_limit")
            }
        }
        guard failures.isEmpty else {
            throw JudgeValidationFailure("\(name): gate failed, accuracy not run: " + failures.joined(separator: "; "))
        }
        return placement
    }

    private static func scoredFailure(_ package: FactJudgePackage, _ row: Case, expected: Double) async -> String? {
        do {
            let judgment = try await package.judge.judge(JudgeClaim.candidate(row.claim), spanText: row.text, source: .localOnly)
            guard case .local(let score) = judgment else { return "\(row.rowID): judgment \(judgment) is not local" }
            return abs(score - expected) <= 0.01 ? nil : "\(row.rowID): p_true \(score), reference \(expected)"
        } catch {
            return "\(row.rowID): \(error)"
        }
    }

    private static func refusalFailure(_ package: FactJudgePackage, _ row: Case) async -> String? {
        do {
            _ = try await package.judge.judge(JudgeClaim.candidate(row.claim), spanText: row.text, source: .localOnly)
            return "\(row.rowID): over-limit claim was not refused"
        } catch FactExtractionError.inferenceFailed(let reason) {
            return reason.hasPrefix(overLimitPrefix) && reason.hasSuffix(overLimitSuffix) ? nil : "\(row.rowID): refused with \(reason)"
        } catch {
            return "\(row.rowID): \(error)"
        }
    }
}
