// GateLivenessEffectsSerial.swift
//
// The serial parent of the two suites that swap the resident's liveness effects:
// ServeGateLivenessExitTests and CommunityResidentGateLivenessExitTests.
//
// `ResidentLivenessExit.withEffects` sets the process-wide effects, and a gate liveness
// reporter reads them when it fires, on the accept thread. Each of these suites swaps in
// effects that record what the reporter does, then makes its own reporter fire. Run side
// by side, one's reporter could fire with the other's effects in place, so they run one
// at a time. No other reporter fires during the tests: the real AriaMcpKit gate's monitor
// waits a 900 s bound, so only these suites' driven reporters fire.
//
// `.serialized` is recursive: the cases of every suite nested in an extension of this one
// run one at a time. Suites elsewhere in the target still run beside them.

import Testing

@Suite("Gate liveness effects: serial", .serialized)
struct GateLivenessEffectsSerial {}
