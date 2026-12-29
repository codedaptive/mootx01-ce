import Testing
@testable import MootInstallerCore

@Suite("Resident finding")
struct ResidentFindingTests {
    @Test func classifiesMarkerAndLiveness() {
        #expect(ResidentFinding.classify(fileExists: false, text: "57574\n123\n4242\n", isLive: { _ in true }) == .markerAbsent)
        #expect(ResidentFinding.classify(fileExists: true, text: nil, isLive: { _ in true }) == .markerUnreadable)
        #expect(ResidentFinding.classify(fileExists: true, text: "garbage", isLive: { _ in true }) == .markerUnreadable)
        #expect(ResidentFinding.classify(fileExists: true, text: "57574\n", isLive: { _ in true }) == .markerWithoutToken(pid: 57574))
        #expect(ResidentFinding.classify(fileExists: true, text: "57574\n123\n4242\n", isLive: { _ in false }) == .notLive(pid: 57574))
        #expect(ResidentFinding.classify(fileExists: true, text: "57574\n123\n4242\n", isLive: { _ in true }) == .live(pid: 57574))
    }

    @Test func heldByUpgradeExplanations() {
        let cases: [(ResidentFinding?, String)] = [
            (nil, "  resident check: the upgrade stopped the daemon before placing binaries and restarts it when it finishes"),
            (.live(pid: 57574), "  resident check: the upgrade stopped the daemon before placing binaries and restarts it when it finishes"),
            (.markerAbsent, "  resident check: estate.pid is absent; the upgrade stopped the daemon before placing binaries and restarts it when it finishes"),
            (.markerUnreadable, "  resident check: estate.pid names no pid; the upgrade stopped the daemon before placing binaries and restarts it when it finishes"),
            (.markerWithoutToken(pid: 57574), "  resident check: estate.pid names pid 57574 with no start token; the upgrade stopped the daemon before placing binaries and restarts it when it finishes"),
            (.notLive(pid: 57574), "  resident check: estate.pid names pid 57574, which is not a live mootx01 process with the recorded start token; the upgrade stopped the daemon before placing binaries and restarts it when it finishes"),
        ]
        for (finding, expected) in cases {
            #expect(ResidentFinding.notServingLine(finding, heldByUpgrade: true) == expected)
        }
    }

    @Test func servingAndExplanations() {
        let cases: [(ResidentFinding?, Bool, String)] = [
            (nil, false, "  resident check: no live resident serves this estate, so the daemon was not stopped"),
            (.live(pid: 57574), true, "  resident check: no live resident serves this estate, so the daemon was not stopped"),
            (.markerAbsent, false, "  resident check: estate.pid is absent; no resident serves this estate, so the daemon was not stopped"),
            (.markerUnreadable, false, "  resident check: estate.pid names no pid; no resident serves this estate, so the daemon was not stopped"),
            (.markerWithoutToken(pid: 57574), false, "  resident check: estate.pid names pid 57574 with no start token, so it names no live resident; the daemon was not stopped"),
            (.notLive(pid: 57574), false, "  resident check: estate.pid names pid 57574, which is not a live mootx01 process with the recorded start token; no resident serves this estate, so the daemon was not stopped"),
        ]
        for (finding, serving, line) in cases {
            #expect((finding?.servesEstate ?? false) == serving)
            #expect(ResidentFinding.notServingLine(finding) == line)
        }
    }
}
