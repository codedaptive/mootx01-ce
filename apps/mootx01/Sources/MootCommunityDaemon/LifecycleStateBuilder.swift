// LifecycleStateBuilder.swift
// JSONValue builders for each EstateLifecycleState variant (CORE-03): raw Keychain keys, SQL text, file handles and unbounded error strings never cross them.

import AriaMCP
import ServingLib

/// Factory methods that build `[String: JSONValue]` dicts for each variant of
/// `EstateLifecycleState` as defined in apps/mootx01/Contracts/community-1.1/contract.json.
///
/// Every method is `internal` — callers are `CommunityEstateLifecycleCoordinator`
/// and the dispatch layer; contract consumers never build these dicts directly.
enum LifecycleStateBuilder {

    // ── Variants with no payload ───────────────────────────────────────────

    static func checking() -> [String: JSONValue] {
        ["state": .string("checking")]
    }

    static func needsCreation() -> [String: JSONValue] {
        ["state": .string("needsCreation")]
    }

    // ── ready ──────────────────────────────────────────────────────────────

    static func ready(estate: EstateSummaryData, receiptID: String) -> [String: JSONValue] {
        [
            "state": .string("ready"),
            "receipt": .object([
                "estate": encodeEstate(estate),
                "receiptID": .string(receiptID),
            ]),
        ]
    }

    // ── blocked ────────────────────────────────────────────────────────────

    /// reason must be one of the contract's bounded `reasonCodes`.
    /// Callers are responsible for only passing reason codes defined in the
    /// contract (estate-corrupt, estate-incompatible, estate-key-missing,
    /// estate-missing, authority-insufficient, migration-interrupted,
    /// migration-required, operation-cancelled, unexpected-failure).
    static func blocked(reason: String) -> [String: JSONValue] {
        ["state": .string("blocked"), "reason": .string(reason)]
    }

    // ── corrupt ────────────────────────────────────────────────────────────

    /// `diagnosis` must be a bounded classification string — NOT a raw SQL
    /// error, NOT a file path, NOT a key material substring. CORE-03.
    static func corrupt(
        estate: EstateSummaryData,
        diagnosis: String,
        choices: [RecoveryChoiceData]
    ) -> [String: JSONValue] {
        [
            "state": .string("corrupt"),
            "estate": encodeEstate(estate),
            "diagnosis": .string(diagnosis),
            "choices": .array(choices.map { encodeChoice($0) }),
        ]
    }

    // ── incompatible ───────────────────────────────────────────────────────

    static func incompatible(estate: EstateSummaryData, reason: String) -> [String: JSONValue] {
        [
            "state": .string("incompatible"),
            "estate": encodeEstate(estate),
            "reason": .string(reason),
        ]
    }

    // ── missingKey ─────────────────────────────────────────────────────────

    static func missingKey(estate: EstateSummaryData, choices: [RecoveryChoiceData]) -> [String: JSONValue] {
        [
            "state": .string("missingKey"),
            "estate": encodeEstate(estate),
            "choices": .array(choices.map { encodeChoice($0) }),
        ]
    }

    // ── chooseExisting ─────────────────────────────────────────────────────

    static func chooseExisting(estates: [EstateSummaryData]) -> [String: JSONValue] {
        ["state": .string("chooseExisting"), "estates": .array(estates.map { encodeEstate($0) })]
    }

    // ── migrationRequired ──────────────────────────────────────────────────

    static func migrationRequired(plan: MigrationPlanData) -> [String: JSONValue] {
        ["state": .string("migrationRequired"), "plan": encodePlan(plan)]
    }

    // ── migrating ──────────────────────────────────────────────────────────

    static func migrating(
        operationID: String,
        plan: MigrationPlanData,
        completedUnits: Int,
        totalUnits: Int
    ) -> [String: JSONValue] {
        [
            "state": .string("migrating"),
            "progress": .object([
                "operationID": .string(operationID),
                "plan": encodePlan(plan),
                "completedUnits": .integer(Int64(completedUnits)),
                "totalUnits": .integer(Int64(totalUnits)),
            ]),
        ]
    }

    // ── cancelled ──────────────────────────────────────────────────────────

    static func cancelled(resumable: Bool) -> [String: JSONValue] {
        ["state": .string("cancelled"), "resumable": .bool(resumable)]
    }

    // MARK: - Encoders

    static func encodeEstate(_ e: EstateSummaryData) -> JSONValue {
        .object([
            "id": .string(e.id),
            "name": .string(e.name),
            "schemaVersion": .string(e.schemaVersion),
        ])
    }

    static func encodeChoice(_ c: RecoveryChoiceData) -> JSONValue {
        .object([
            "id": .string(c.id),
            "title": .string(c.title),
            "consequence": .string(c.consequence),
            "isDestructive": .bool(c.isDestructive),
        ])
    }

    static func encodePlan(_ p: MigrationPlanData) -> JSONValue {
        .object([
            "id": .string(p.id),
            "estate": encodeEstate(p.estate),
            "sourceVersion": .string(p.sourceVersion),
            "targetVersion": .string(p.targetVersion),
            "expectedEffect": .string(p.expectedEffect),
        ])
    }
}
