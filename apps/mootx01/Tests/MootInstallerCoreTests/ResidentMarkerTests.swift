// ResidentMarkerTests.swift
//
// The resident marker names its writer three ways (pid, start token, port)
// and a reader trusts it only when a live mootx01 process with that pid and
// that start token exists. A pid alone is reused by the operating system: a
// marker left by a resident that exited named another mootx01 process, and
// a stdio serve forwarded to the wrong daemon.
//
// This suite holds the pure parse and text form; the liveness proofs against
// real processes are ResidentMarkerSpawnTests (integration).

import Foundation
import Testing
@testable import MootInstallerCore

@Suite("Resident marker")
struct ResidentMarkerTests {

    @Test("the marker round-trips pid, start token and port, and a bare pid still parses")
    func roundTrip() {
        let marker = ResidentMarker(pid: 4242, startToken: 1_758_400_000_123_456, port: 4243)
        #expect(marker.fileText == "4242\n1758400000123456\n4243\n")
        #expect(ResidentMarker.parse(marker.fileText) == marker)
        #expect(ResidentMarker.parse("4242\n") == ResidentMarker(pid: 4242, startToken: nil, port: nil))
        #expect(ResidentMarker.parse("4242") == ResidentMarker(pid: 4242, startToken: nil, port: nil))
        #expect(ResidentMarker.parse("not-a-pid\n") == nil)
        #expect(ResidentMarker.parse("0\n") == nil)
        #expect(ResidentMarker(pid: 7, startToken: nil, port: 9).fileText == "7\n",
                "a port is written only under a token, so the line positions are fixed")
    }
}
