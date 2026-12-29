// UpgradeSchemaStepOrderTests.swift
//
// The upgrade's schema step repairs the SQLite audit chronology before every
// schema-capable operation: the order is read from the real step through
// `UpgradeCommand.schemaStepRecorder`, one estate shape per row, one arm of the step each.
// Integration kind: real SQLite files under a temporary directory.
// The Rust twin is `the_schema_step_repairs_before_every_schema_operation`
// (rust/tests/integration/upgrade_schema_step_order.rs). The estates are built in
// UpgradeSchemaStepOrderSupport.swift.

#if os(macOS)
import Foundation
import GeniusLocusKit
import Mootx01TestSupport
import Testing
@testable import MootInstallerCore
@testable import mootx01

@Suite("Upgrade schema step: operation order", .sharesProcessEnvironment, .quietOutput)
struct UpgradeSchemaStepOrderTests {
    typealias Operation = UpgradeCommand.SchemaStepOperation

    enum Shape: Sendable {
        case reserve12Fixture
        case healthyCurrent
        case ledgerLoweredTo23
        case ledgerOnlyAt18
    }

    struct Row: Sendable, CustomTestStringConvertible {
        let shape: Shape
        let expected: [Operation]
        let refusal: UpgradeCommand.StepRefusal?
        var testDescription: String { "\(shape)" }
    }

    static let rows: [Row] = [
        Row(shape: .reserve12Fixture, expected: [.auditRepair, .storageLayoutUpgrade, .formatStamp], refusal: nil),
        Row(shape: .healthyCurrent, expected: [.auditRepair, .storageLayoutUpgrade, .schemaOpen], refusal: nil),
        Row(shape: .ledgerLoweredTo23, expected: [.auditRepair, .storageLayoutUpgrade, .locusKitUpgrade, .schemaOpen], refusal: nil),
        Row(shape: .ledgerOnlyAt18, expected: [], refusal: .unsupportedSchema(18)),
    ]

    @Test("the schema step repairs the audit chronology before every schema-capable operation",
          arguments: rows)
    func theSchemaStepRepairsBeforeEverySchemaOperation(_ row: Row) async throws {
        try await Self.withRegisteredEstate(row.shape) { record, home in
            let command = try UpgradeCommand.parse(["--backfill-only", "--db", Self.estateName])
            let log = OperationLog()
            var thrown: (any Error)?
            do {
                try await LaunchAgent.$launchctlExecutor.withValue(launchctlAbsent) {
                    try await UpgradeCommand.$schemaStepRecorder.withValue({ log.append($0) }) {
                        try await command.performEstateStep(.schema, route: .estateOnly, estate: record,
                            home: home, provideKey: nil, now: Date(timeIntervalSince1970: 1_700_000_000.123))
                    }
                }
            } catch {
                thrown = error
            }

            #expect(log.recorded == row.expected, "operation order for \(row.shape)")
            if let refusal = row.refusal {
                #expect(thrown as? UpgradeCommand.StepRefusal == refusal, "thrown: \(String(describing: thrown))")
            } else {
                #expect(thrown == nil, "the step must complete: \(String(describing: thrown))")
            }
        }
    }
}
#endif
