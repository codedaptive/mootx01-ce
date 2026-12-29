// ResidentArrayStoreTests+TempNameEdgeCases.swift
//
// ResidentArrayStore temp cleanup: unparsable names, out-of-range pids and the
// legacy fixed name. The suite: ResidentArrayStoreTests.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

extension ResidentArrayStoreTests {
    @Test func tempDecisionLeavesUnparsableNames() {
        var probed: [UInt32] = []
        for candidate in [
            "estate.vectors.vec.12a.0123456789abcdef0123456789abcdef.1.tmp",
            "estate.vectors.vec.777.0123456789ABCDEF0123456789ABCDEF.1.tmp",
            "estate.vectors.vec.777.0123456789abcdef0123456789abcde.1.tmp",
            "estate.vectors.vec.777.0123456789abcdef0123456789abcdef0.1.tmp",
            "estate.vectors.vec.777.0123456789abcdef0123456789abcdef.x.tmp",
            "estate.vectors.vec.777.0123456789abcdef0123456789abcdef..tmp",
            "estate.vectors.vec.777.0123456789abcdef0123456789abcdef.1.tmpx",
            "estate.vectors.vec",
            "estate.vectors.vec.777.0123456789abcdef0123456789abcdef.1",
        ] {
            let discard = ResidentArrayStore.shouldDiscardTemp(
                named: candidate, besideSidecarNamed: "estate.vectors.vec", ownPid: 4242
            ) { pid in
                probed.append(pid)
                return false
            }
            #expect(!discard, "Unexpected deletion decision for \(candidate)")
        }
        #expect(probed.isEmpty)
    }

    @Test func tempDecisionLeavesPidZeroAndOutOfRange() {
        var probed: [UInt32] = []
        for candidate in [
            "estate.vectors.vec.0.0123456789abcdef0123456789abcdef.1.tmp",
            "estate.vectors.vec.4294967296.0123456789abcdef0123456789abcdef.1.tmp",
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

    @Test func tempDecisionDeletesTheLegacyFixedName() {
        var probed: [UInt32] = []
        let discard = ResidentArrayStore.shouldDiscardTemp(
            named: "estate.vectors.vec.tmp", besideSidecarNamed: "estate.vectors.vec", ownPid: 4242
        ) { pid in
            probed.append(pid)
            return false
        }
        #expect(discard)
        #expect(probed.isEmpty)
    }
}
