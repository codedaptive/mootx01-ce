// ResidentArrayStoreTests+TempNames.swift
//
// ResidentArrayStore temp file names and which temps a cleanup keeps or deletes.
// The suite: ResidentArrayStoreTests.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

extension ResidentArrayStoreTests {
    // MARK: — Sidecar temp of an unfinished write

    @Test func twoTempNamesForOneSidecarDiffer() throws {
        let url = URL(fileURLWithPath: "/scratch/estate.vectors.vec")
        let first = ResidentArrayStore.sidecarTempURL(url)
        let second = ResidentArrayStore.sidecarTempURL(url)
        #expect(first != second)
        #expect(first.deletingLastPathComponent() == url.deletingLastPathComponent())
        #expect(second.deletingLastPathComponent() == url.deletingLastPathComponent())

        let pattern = "^estate\\.vectors\\.vec\\.\(getpid())\\.([0-9a-f]{32})\\.([0-9]+)\\.tmp$"
        let regex = try NSRegularExpression(pattern: pattern)
        let firstName = first.lastPathComponent as NSString
        let secondName = second.lastPathComponent as NSString
        let firstMatch = regex.firstMatch(in: firstName as String, range: NSRange(location: 0, length: firstName.length))
        let secondMatch = regex.firstMatch(in: secondName as String, range: NSRange(location: 0, length: secondName.length))
        #expect(firstMatch != nil)
        #expect(secondMatch != nil)
        let a = try #require(firstMatch)
        let b = try #require(secondMatch)
        #expect(firstName.substring(with: a.range(at: 1)) == secondName.substring(with: b.range(at: 1)))
        #expect(firstName.substring(with: a.range(at: 2)) != secondName.substring(with: b.range(at: 2)))
    }

    @Test func tempDecisionKeepsOwnPidWhateverToken() {
        var probed: [UInt32] = []
        for candidate in [
            "estate.vectors.vec.4242.0123456789abcdef0123456789abcdef.1.tmp",
            "estate.vectors.vec.4242.ffffffffffffffffffffffffffffffff.2.tmp",
        ] {
            let discard = ResidentArrayStore.shouldDiscardTemp(
                named: candidate, besideSidecarNamed: "estate.vectors.vec", ownPid: 4242
            ) { pid in
                probed.append(pid)
                return false
            }
            #expect(!discard)
        }
        #expect(probed.isEmpty)
    }

    @Test func tempDecisionKeepsALiveOtherProcess() {
        var probed: [UInt32] = []
        let discard = ResidentArrayStore.shouldDiscardTemp(
            named: "estate.vectors.vec.777.0123456789abcdef0123456789abcdef.1.tmp",
            besideSidecarNamed: "estate.vectors.vec", ownPid: 4242
        ) { pid in
            probed.append(pid)
            return true
        }
        #expect(!discard)
        #expect(probed == [777])
    }

    @Test func tempDecisionDeletesADeadOtherProcess() {
        var probed: [UInt32] = []
        let discard = ResidentArrayStore.shouldDiscardTemp(
            named: "estate.vectors.vec.777.0123456789abcdef0123456789abcdef.1.tmp",
            besideSidecarNamed: "estate.vectors.vec", ownPid: 4242
        ) { pid in
            probed.append(pid)
            return false
        }
        #expect(discard)
        #expect(probed == [777])
    }

    @Test func tempDecisionLeavesOtherSidecarsTemps() {
        var probed: [UInt32] = []
        for candidate in [
            "other.vec.777.0123456789abcdef0123456789abcdef.1.tmp",
            "other.vec.tmp",
        ] {
            let discard = ResidentArrayStore.shouldDiscardTemp(
                named: candidate, besideSidecarNamed: "estate.vectors.vec", ownPid: 4242
            ) { pid in
                probed.append(pid)
                return false
            }
            #expect(!discard)
        }
        #expect(probed.isEmpty)
    }
}
