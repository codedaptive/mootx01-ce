// UpgradeCommandSourceTests+RouteOrder.swift
//
// The estate route orders, the command's single clock read and the recall
// convergence call site.
// Part of the UpgradeCommandSourceTests suite (described in UpgradeCommandSourceTests.swift).

import Foundation
import Testing

extension UpgradeCommandSourceTests {

    @Test("recall time convergence runs directly after the shared-content reclaim at every call site")
    func recallTimeConvergenceFollowsTheReclaimEverywhere() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)
        let lines = source.components(separatedBy: "\n").map { $0.trimmingCharacters(in: .whitespaces) }
        let sites = lines.indices.filter {
            lines[$0].hasSuffix("await runRecallTimeConvergence(estate: estate, home: home, admission: admission, now: now)")
        }
        #expect(sites.count == 1, "the production dispatcher owns the single actual function call")
        for site in sites {
            #expect(lines[site - 1].hasSuffix("await runSharedContentReclaimIfPending(estate: estate, home: home, admission: admission, now: now)"),
                    "line \(site + 1) does not follow the shared-content reclaim")
            let vacuum = lines[..<site].lastIndex { $0.hasSuffix("await runWholeRecordVacuum(estate: estate, home: home, now: now)") }
            #expect(vacuum != nil, "no whole-record vacuum precedes line \(site + 1)")
        }
    }

    @Test("the command reads now once and every estate step uses that instant")
    func commandReadsNowOnceAndEveryEstateStepTakesIt() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)
        let run = Self.functionBody(in: source, header: "func run(provideKey:")
        #expect(run.joined(separator: "\n").components(separatedBy: "Date()").count - 1 == 1)
        #expect(run.contains { $0.trimmingCharacters(in: .whitespaces) == "let now = Date()" })
        // Gatekeeper's quarantine attribute records download time, not estate data.
        let quarantineLine = "let qts = String(Int(Date().timeIntervalSince1970), radix: 16)"
        let lines = source.components(separatedBy: "\n").map { $0.trimmingCharacters(in: .whitespaces) }
        #expect(lines.filter { $0 == quarantineLine }.count <= 1)
        let estateClockReads = lines.filter { $0 != quarantineLine }.joined(separator: "\n")
        #expect(estateClockReads.components(separatedBy: "Date()").count - 1 == 1,
                "only the executing command may read the estate's wall clock")
        for header in ["private func runSchemaUpgrade(", "private func runMatrixRecordsUpgrade("] {
            let body = Self.functionBody(in: source, header: header)
            #expect(!body.isEmpty, "missing \(header)")
            #expect(!body.contains { $0.contains("Date()") }, "\(header) must use the command instant")
        }
    }

    @Test("convergence runs SSC facts after the fact source repair and before search projection")
    func convergenceOrdersSSCFactsBackfill() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)
        let convergenceStart = try #require(source.range(of: "static let convergeOrder:")?.lowerBound)
        let convergenceEnd = try #require(
            source.range(of: "static func runEstateSteps", range: convergenceStart..<source.endIndex)?.lowerBound)
        let convergence = source[convergenceStart..<convergenceEnd]
        let repairAt = try #require(convergence.range(of: ".factSourceRegradeRepair")?.lowerBound)
        let factsAt = try #require(convergence.range(of: ".sscFactsBackfill")?.lowerBound)
        let projectionAt = try #require(convergence.range(of: ".searchProjectionBackfill")?.lowerBound)
        #expect(repairAt < factsAt && factsAt < projectionAt,
                "convergence must run fact source repair -> SSC facts -> search projection")
    }

    @Test("every route begins with schema, matrix records, the legacy opt-out fold and the refresh, and only the dispatcher runs them")
    func everyRouteBeginsWithSchemaMatrixRetireRefresh() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)
        let prefix = "[\n        .schema, .matrixRecords, .retireLegacyEncryptionOptOut, .refreshManifest,\n"
        #expect(source.contains("static let estateOnlyOrder: [EstateStep] = " + prefix))
        #expect(source.contains("static let convergeOrder: [EstateStep] = " + prefix))
        #expect(source.contains("static let alreadyCurrentOrder = estateOnlyOrder"))
        func count(_ text: String) -> Int { source.components(separatedBy: text).count - 1 }
        #expect(count("try await performEstateStep(step, route: ") == 3,
                "the --backfill-only phase, the up-to-date phase and runConvergence dispatch the steps")
        #expect(count("await runSchemaUpgrade(estate: estate, home: home, admission: admission, now: now)") == 1)
    }
}
