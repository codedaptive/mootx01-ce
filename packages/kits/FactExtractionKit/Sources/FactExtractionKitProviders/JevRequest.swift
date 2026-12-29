import Foundation
import FactExtractionKit

/// The Jev request and answer, exactly as the lab's `run_jev_judge.py` built
/// and read them (`typesafe_sdk` 0.7.2 wire form). Rust twins: `jev_body`, `jev_claim` and `jev_p_true` in `jev_fact_judge/`.
public enum JevRequest {
    /// The one fixed endpoint.
    public static let endpoint = URL(string: "https://api.typesafe.ai/v1/systemone")!
    /// The model.
    public static let model = "jev-latest"
    /// The question's name.
    public static let questionName = "stated"
    /// The noul's instructions (run_jev_judge.py `Q['stated']`).
    public static let instructions = "Is the fact true according to the text: does the text state or clearly imply it, with every value in the fact supported by the text, and does it match the meaning of its template?"
    /// The noul's `true` criterion.
    public static let criterionTrue = "the text states or clearly implies the fact, and the fact fits the template meaning"
    /// The noul's `false` criterion.
    public static let criterionFalse = "the text does not support the fact, a value is wrong or invented, or it does not fit the template meaning"
    /// The response size cap: 64 KiB. A `stated` answer is a few hundred
    /// bytes; anything near the cap is not an answer.
    public static let maximumResponseBytes = 65_536
    /// The read and write timeout, in seconds (the TypeSafe SDK's default).
    public static let timeoutSeconds: Double = 10

    /// The fact as the lab wrote it: `<template>: <field> = <value>; ...`,
    /// each non-blank field once, in field-name order.
    public static func claim(_ candidate: FactJudgeCandidate) -> String {
        let parts = candidate.fields.keys.sorted { Array($0.utf8).lexicographicallyPrecedes(Array($1.utf8)) }.compactMap { name -> String? in
            let value = candidate.fields[name]!
            return value.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty ? nil : "\(name) = \(value)"
        }
        return candidate.template + ": " + parts.joined(separator: "; ")
    }

    /// The POST body: sorted-key JSON, `/` unescaped, so both ports send the
    /// same bytes.
    ///
    /// - Throws: when the text does not encode.
    public static func body(candidate: FactJudgeCandidate, spanText: String, meaning: String) throws -> Data {
        let object: [String: Any] = [
            "state": ["text": spanText, "fact": claim(candidate), "template meaning": candidate.template + ": " + meaning],
            "model": model,
            "questions": [questionName: ["type": "noul", "instructions": instructions,
                                         "criteria": ["true": criterionTrue, "false": criterionFalse]]],
        ]
        return try JSONSerialization.data(withJSONObject: object, options: [.sortedKeys, .withoutEscapingSlashes])
    }

    /// Jev's p(true) in `response`: `answers.stated.noul` of a 200 answer.
    ///
    /// - Throws: `JevJudgeFailure.rateLimited` for 429, `.redirect` for a
    ///   3xx, `.status` for any other non-200, `.oversized` past the cap, and
    ///   `.malformed` for a body that is not a JSON object holding a finite
    ///   number in [0, 1] at that path.
    public static func pTrue(from response: JevHTTPResponse) throws -> Double {
        switch response.status {
        case 200: break
        case 429: throw JevJudgeFailure.rateLimited
        case 300...399: throw JevJudgeFailure.redirect
        default: throw JevJudgeFailure.status(response.status)
        }
        guard response.body.count <= maximumResponseBytes else { throw JevJudgeFailure.oversized }
        guard let root = try? JSONSerialization.jsonObject(with: response.body) as? [String: Any],
              let answers = root["answers"] as? [String: Any],
              let stated = answers[questionName] as? [String: Any],
              let number = stated["noul"] as? NSNumber,
              CFGetTypeID(number) != CFBooleanGetTypeID() else {
            throw JevJudgeFailure.malformed
        }
        let value = number.doubleValue
        guard value.isFinite, (0...1).contains(value) else { throw JevJudgeFailure.malformed }
        return value
    }
}
