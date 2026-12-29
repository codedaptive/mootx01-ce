// EstateLifecyclePayload.swift
//
// An estate lifecycle state (`EstateLifecycleState` in the Community contract),
// read from the whole `structuredContent` of a `moot_community_estate_*` result.
// It is the body of `GET /api/lane/estate` and the `lifecycle` of every estate
// action's answer.
//
// Only the keys the state's variant carries pass through; a daemon reason passes
// through `EstateReasonCodes.filter`, so an unlisted code reaches the page as
// `unknown`.

import Foundation

/// One lifecycle state: `state`, plus the fields its variant carries. Fields
/// the variant does not carry are nil and are not written.
struct EstateLifecyclePayload: Codable, Equatable, Sendable {
    let state: String
    let estates: [EstateSummaryPayload]?
    let estate: EstateSummaryPayload?
    let choices: [RecoveryChoicePayload]?
    let diagnosis: String?
    let reason: String?
    let plan: MigrationPlanPayload?
    let progress: MigrationProgressPayload?
    let receipt: EstateReceiptPayload?
    let resumable: Bool?

    enum CodingKeys: String, CodingKey, Hashable {
        case state, estates, estate, choices, diagnosis, reason, plan, progress, receipt, resumable
    }

    /// Each variant's name and the fields it requires (and the only ones read).
    private static let variants: [String: Set<CodingKeys>] = [
        "checking": [], "needsCreation": [], "chooseExisting": [.estates],
        "missingKey": [.estate, .choices], "corrupt": [.estate, .diagnosis, .choices],
        "incompatible": [.estate, .reason], "migrationRequired": [.plan], "migrating": [.progress],
        "ready": [.receipt], "cancelled": [.resumable], "blocked": [.reason],
    ]

    /// Nil unless `state` is a JSON object whose `state` names a known variant
    /// and which has every field that variant requires, each with its type.
    init?(state: Data) {
        guard let payload = try? JSONDecoder().decode(Self.self, from: state) else { return nil }
        self = payload
    }

    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        state = try container.decode(String.self, forKey: .state)
        guard let keys = Self.variants[state] else {
            throw DecodingError.dataCorruptedError(forKey: .state, in: container, debugDescription: "unknown state")
        }
        func field<Value: Decodable>(_ key: CodingKeys) throws -> Value? {
            keys.contains(key) ? try container.decode(Value.self, forKey: key) : nil
        }
        estates = try field(.estates)
        estate = try field(.estate)
        choices = try field(.choices)
        diagnosis = try field(.diagnosis)
        reason = try (field(.reason) as String?).map(EstateReasonCodes.filter)
        plan = try field(.plan)
        progress = try field(.progress)
        receipt = try field(.receipt)
        resumable = try field(.resumable)
    }
}
