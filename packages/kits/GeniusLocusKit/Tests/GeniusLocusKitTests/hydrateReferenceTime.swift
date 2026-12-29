// hydrateReferenceTime.swift
// Fixed clock shared by the hydrate, vector-sidecar and matrix-record suites;
// design notes are in HydrateRoundTripTests.swift.

import Foundation

// Fixed timestamp for test determinism — avoids Date() inside engine calls
// per GENIUSLOCUSKIT_SPEC I-8 (`now` passed in as a parameter).
let hydrateReferenceTime = Date(timeIntervalSince1970: 1_750_000_000)
