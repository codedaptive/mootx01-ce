import Testing
import Foundation
@testable import LocusKit

/// Tests for `KGFact` value type and its operational accessors per
/// `docs/reference/GENIUSLOCUS_ARCHITECTURE_SPEC.md` § 4.1 and § 5.6.
///
/// Covers KGFact value/accessor behavior: the four operational enums
/// and bitmap accessor round-trips. Persistence coverage lives in
/// `KGFactStoreTests.swift`. The tests are in the KGFactTests+<Part>.swift
/// files beside this one.
@Suite("KGFactTests", .scratchDirectory)
struct KGFactTests {
}
