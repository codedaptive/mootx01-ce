// DrainClosesEstateTests.swift
//
// The serial parent of this target's CLI suites that share process-wide state.
// The drain write-ahead-log check is in the integration target
// (`DrainWriteAheadLogIntegrationTests`): it opens a real estate on disk.

#if os(macOS)
import Testing

@Suite("mootx01 drain closes the estate", .serialized)
struct DrainClosesEstateTests {}
#endif
