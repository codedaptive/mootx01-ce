// TemplateMaskTests.swift
// The KGFact template-mask suite and its shared filing date; the tests are in TemplateMaskTests+*.swift.
import Foundation
import Testing
@testable import LocusKit

/// ADR-037 template mask on KGFact: encode/decode against the shared vector,
/// the wire form, the row codec, the fact-query filter and the registry
/// record of template bits.
@Suite("KGFact template mask (ADR-037)", .serialized, .scratchDirectory)
struct TemplateMaskTests {
    static let filedAt = Date(timeIntervalSince1970: 1_800_000_000)
}
