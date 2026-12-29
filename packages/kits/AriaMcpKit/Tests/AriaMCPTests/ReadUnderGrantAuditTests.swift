import Foundation
import LocusKit
import Testing
@testable import AriaMCP

@Suite("Read under grant audit admission")
struct ReadUnderGrantAuditTests {
    private let estateID = UUID(uuidString: "ABCDEF01-2345-6789-ABCD-EF0123456789")!
    private let grantID = UUID(uuidString: "FEDCBA98-7654-3210-FEDC-BA9876543210")!
    private enum AuditFailure: Error { case refused }
    private enum RerunFailure: Error { case unavailable }

    @Test func admitDropsADrawerWhoseAuditFailedAndKeepsOneThatPassed() async {
        let normal = ReadUnderGrantCandidate(id: "normal", sensitivity: .normal)
        let failed = ReadUnderGrantCandidate(id: "failed", sensitivity: .restricted)
        let passed = ReadUnderGrantCandidate(id: "passed", sensitivity: .secret)
        var audited: [String] = []
        let result = await ReadUnderGrantAudit.admit(
            [normal, failed, passed], estateID: estateID, grantID: grantID
        ) { candidate in
            audited.append(candidate.id)
            if candidate.id == "failed" { throw AuditFailure.refused }
        }
        #expect(result.admitted == [normal, passed])
        #expect(result.failedIDs == ["failed"])
        #expect(audited == ["failed", "passed"])
    }

    @Test func admitNeverAuditsNormalOrElevatedDrawers() async {
        let normal = ReadUnderGrantCandidate(id: "normal", sensitivity: .normal)
        let elevated = ReadUnderGrantCandidate(id: "elevated", sensitivity: .elevated)
        var audited: [String] = []
        let result = await ReadUnderGrantAudit.admit(
            [elevated, normal], estateID: estateID, grantID: grantID
        ) { candidate in
            audited.append(candidate.id)
            throw AuditFailure.refused
        }
        #expect(result.admitted == [elevated, normal])
        #expect(result.failedIDs.isEmpty)
        #expect(result.lines.isEmpty)
        #expect(audited.isEmpty)
    }

    @Test func admitWritesOneExactLinePerFailedAudit() async {
        let first = ReadUnderGrantCandidate(id: "AABBCCDD-0000-0000-0000-000000000001", sensitivity: .restricted)
        let second = ReadUnderGrantCandidate(id: "AABBCCDD-0000-0000-0000-000000000002", sensitivity: .secret)
        let result = await ReadUnderGrantAudit.admit(
            [first, second], estateID: estateID, grantID: grantID
        ) { _ in throw AuditFailure.refused }
        #expect(result.admitted.isEmpty)
        #expect(result.failedIDs == [first.id, second.id])
        #expect(result.lines == [
            "[aria-mcp] sensitivity read-under-grant audit failed: estate=abcdef01-2345-6789-abcd-ef0123456789 drawer=aabbccdd-0000-0000-0000-000000000001 grant=fedcba98-7654-3210-fedc-ba9876543210",
            "[aria-mcp] sensitivity read-under-grant audit failed: estate=abcdef01-2345-6789-abcd-ef0123456789 drawer=aabbccdd-0000-0000-0000-000000000002 grant=fedcba98-7654-3210-fedc-ba9876543210",
        ])
    }

    @Test func diagnosticLineSaysNoneWithoutAGrantID() {
        let line = ReadUnderGrantAudit.diagnosticLine(
            estateID: estateID, drawerID: "AABBCCDD-0000-0000-0000-000000000001", grantID: nil
        )
        #expect(line == "[aria-mcp] sensitivity read-under-grant audit failed: estate=abcdef01-2345-6789-abcd-ef0123456789 drawer=aabbccdd-0000-0000-0000-000000000001 grant=none")
    }

    @Test func admitWithRerunDoesNotRerunWhenEveryAuditPasses() async {
        let normal = ReadUnderGrantCandidate(id: "normal", sensitivity: .normal)
        let restricted = ReadUnderGrantCandidate(id: "restricted", sensitivity: .restricted)
        var reruns = 0
        let result = await ReadUnderGrantAudit.admitWithRerun(
            initial: [normal, restricted], estateID: estateID, grantID: grantID,
            audit: { _ in }, rerun: { _ in reruns += 1; return [] }
        )
        #expect(result.admitted == [normal, restricted])
        #expect(result.failedIDs.isEmpty)
        #expect(result.lines.isEmpty)
        #expect(reruns == 0)
    }

    @Test func admitWithRerunExcludesTheFailedIDsAndAuditsNewRestrictedHits() async {
        let failed = ReadUnderGrantCandidate(id: "failed", sensitivity: .restricted)
        let passed = ReadUnderGrantCandidate(id: "passed", sensitivity: .secret)
        let normal = ReadUnderGrantCandidate(id: "normal", sensitivity: .normal)
        var exclusions: [Set<String>] = []
        var audited: [String] = []
        let result = await ReadUnderGrantAudit.admitWithRerun(
            initial: [failed], estateID: estateID, grantID: grantID,
            audit: { candidate in
                audited.append(candidate.id)
                if candidate.id == "failed" { throw AuditFailure.refused }
            }, rerun: { ids in
                exclusions.append(ids)
                return [normal, passed, failed]
            }
        )
        #expect(exclusions == [["failed"]])
        #expect(audited == ["failed", "passed"])
        #expect(result.admitted == [normal, passed])
        #expect(result.failedIDs == ["failed"])
        #expect(result.lines.count == 1)
    }

    @Test func admitWithRerunNeverAuditsAnIDTwice() async {
        let passed = ReadUnderGrantCandidate(id: "passed", sensitivity: .restricted)
        let failed = ReadUnderGrantCandidate(id: "failed", sensitivity: .secret)
        let newFailure = ReadUnderGrantCandidate(id: "new-failure", sensitivity: .restricted)
        var audited: [String] = []
        var exclusions: [Set<String>] = []
        let result = await ReadUnderGrantAudit.admitWithRerun(
            initial: [passed, passed, failed, failed], estateID: estateID, grantID: grantID,
            audit: { candidate in
                audited.append(candidate.id)
                if candidate.id != "passed" { throw AuditFailure.refused }
            }, rerun: { ids in
                exclusions.append(ids)
                return ids.contains("new-failure") ? [failed, passed] : [failed, passed, newFailure]
            }
        )
        #expect(audited == ["passed", "failed", "new-failure"])
        #expect(exclusions == [["failed"], ["failed", "new-failure"]])
        #expect(result.admitted == [passed])
        #expect(result.failedIDs == ["failed", "new-failure"])
        #expect(result.lines.count == 2)
    }

    @Test func admitWithRerunStopsAtTheBoundAndDropsUnauditedRestrictedHits() async {
        let normal = ReadUnderGrantCandidate(id: "normal", sensitivity: .normal)
        let initial = ReadUnderGrantCandidate(id: "restricted-0", sensitivity: .restricted)
        var reruns = 0
        var exclusions: [Set<String>] = []
        let result = await ReadUnderGrantAudit.admitWithRerun(
            initial: [initial], estateID: estateID, grantID: grantID,
            audit: { _ in throw AuditFailure.refused }, rerun: { ids in
                exclusions.append(ids)
                reruns += 1
                return [normal, ReadUnderGrantCandidate(id: "restricted-\(reruns)", sensitivity: .restricted)]
            }
        )
        #expect(ReadUnderGrantAudit.maximumReruns == 3)
        #expect(reruns == 3)
        #expect(exclusions == [
            ["restricted-0"], ["restricted-0", "restricted-1"],
            ["restricted-0", "restricted-1", "restricted-2"],
        ])
        #expect(result.admitted == [normal])
        #expect(result.failedIDs == ["restricted-0", "restricted-1", "restricted-2", "restricted-3"])
        #expect(result.lines.count == 4)
    }

    @Test func admitWithRerunServesTheFirstResultWhenTheFirstRerunFails() async {
        let normal = ReadUnderGrantCandidate(id: "normal", sensitivity: .normal)
        let failed = ReadUnderGrantCandidate(id: "AABBCCDD-0000-0000-0000-000000000001", sensitivity: .restricted)
        var reruns = 0
        let result = await ReadUnderGrantAudit.admitWithRerun(
            initial: [normal, failed], estateID: estateID, grantID: grantID,
            audit: { _ in throw AuditFailure.refused }, rerun: { _ in
                reruns += 1
                throw RerunFailure.unavailable
            }
        )
        #expect(result.admitted == [normal])
        #expect(result.failedIDs == ["AABBCCDD-0000-0000-0000-000000000001"])
        #expect(result.lines == [
            "[aria-mcp] sensitivity read-under-grant audit failed: estate=abcdef01-2345-6789-abcd-ef0123456789 drawer=aabbccdd-0000-0000-0000-000000000001 grant=fedcba98-7654-3210-fedc-ba9876543210",
            "[aria-mcp] sensitivity read-under-grant rerun failed: estate=abcdef01-2345-6789-abcd-ef0123456789 grant=fedcba98-7654-3210-fedc-ba9876543210",
        ])
        #expect(reruns == 1)
    }

    @Test func admitWithRerunServesTheGatedResultWhenARerunFails() async {
        let normal = ReadUnderGrantCandidate(id: "normal", sensitivity: .normal)
        let first = ReadUnderGrantCandidate(id: "AABBCCDD-0000-0000-0000-000000000001", sensitivity: .restricted)
        let passed = ReadUnderGrantCandidate(id: "AABBCCDD-0000-0000-0000-000000000002", sensitivity: .secret)
        let second = ReadUnderGrantCandidate(id: "AABBCCDD-0000-0000-0000-000000000003", sensitivity: .restricted)
        var reruns = 0
        let result = await ReadUnderGrantAudit.admitWithRerun(
            initial: [normal, first], estateID: estateID, grantID: grantID,
            audit: { candidate in
                if candidate.id == "AABBCCDD-0000-0000-0000-000000000001" ||
                    candidate.id == "AABBCCDD-0000-0000-0000-000000000003" {
                    throw AuditFailure.refused
                }
            }, rerun: { _ in
                reruns += 1
                if reruns == 1 { return [normal, passed, second] }
                throw RerunFailure.unavailable
            }
        )
        #expect(result.admitted == [normal, passed])
        #expect(result.failedIDs == [
            "AABBCCDD-0000-0000-0000-000000000001",
            "AABBCCDD-0000-0000-0000-000000000003",
        ])
        #expect(result.lines == [
            "[aria-mcp] sensitivity read-under-grant audit failed: estate=abcdef01-2345-6789-abcd-ef0123456789 drawer=aabbccdd-0000-0000-0000-000000000001 grant=fedcba98-7654-3210-fedc-ba9876543210",
            "[aria-mcp] sensitivity read-under-grant audit failed: estate=abcdef01-2345-6789-abcd-ef0123456789 drawer=aabbccdd-0000-0000-0000-000000000003 grant=fedcba98-7654-3210-fedc-ba9876543210",
            "[aria-mcp] sensitivity read-under-grant rerun failed: estate=abcdef01-2345-6789-abcd-ef0123456789 grant=fedcba98-7654-3210-fedc-ba9876543210",
        ])
        #expect(reruns == 2)
    }

    @Test func admitWithRerunNamesNoGrantWhenARerunFailsWithoutOne() async {
        let failed = ReadUnderGrantCandidate(id: "AABBCCDD-0000-0000-0000-000000000001", sensitivity: .restricted)
        let result = await ReadUnderGrantAudit.admitWithRerun(
            initial: [failed], estateID: estateID, grantID: nil,
            audit: { _ in throw AuditFailure.refused },
            rerun: { _ in throw RerunFailure.unavailable }
        )
        #expect(result.admitted.isEmpty)
        #expect(result.lines == [
            "[aria-mcp] sensitivity read-under-grant audit failed: estate=abcdef01-2345-6789-abcd-ef0123456789 drawer=aabbccdd-0000-0000-0000-000000000001 grant=none",
            "[aria-mcp] sensitivity read-under-grant rerun failed: estate=abcdef01-2345-6789-abcd-ef0123456789 grant=none",
        ])
    }

    // Swift-only: Rust has no grounded synthesis.
    @Test func synthesisFilterAdmitsOnlyElevatedOrPassedRestrictedDrawers() {
        let filter = ReadUnderGrantAudit.synthesisFilter(passedRestrictedIDs: ["passed-a", "passed-b"])
        guard case let .any(parts) = filter, parts.count == 2,
              case let .sensitivityAtMost(ceiling) = parts[0],
              case let .idIn(ids) = parts[1] else {
            Issue.record("expected the elevated-or-audited ID filter")
            return
        }
        #expect(ceiling == .elevated)
        #expect(ids == ["passed-a", "passed-b"])
    }
}
