// Vector loading and comparison for the G-16 oracle-parity tests (the G16*ParityTests.swift files).
//
// The tests check the Swift port against the shared vectors in
// Vectors/g16-oracle-parity.json. The vectors come from the frozen Python
// oracle through Oracle/gen_g16_vectors.py. Each test covers one section
// and records every mismatching case by name.
//
// Conventions used by every check:
// - Offsets are zero-based Unicode scalar indices, half-open.
// - Text is compared by UTF-8 bytes. Swift String == uses canonical
//   equivalence, which would equate U+0130 with "I" followed by U+0307 and
//   hide a divergence.
// - Structured results are compared as sorted-key JSON text, so each
//   expectation is read from the vector file in the shape it is stored in.
// - The py_whitespace_tokens section has no oracle. Its expected values are
//   Python str semantics (isspace and strip), as the vector file states.
//
// Not tested directly: pySplitlines. No vector section supplies its expected
// values, so no test is written for it.

import Foundation
import Testing
@testable import ContextDistillLib

// MARK: - Vector loading and comparison

/// Returns the cases of one section of `Vectors/g16-oracle-parity.json`.
func g16Cases(_ section: String) throws -> [[String: Any]] {
    let url = try #require(Bundle.module.url(
        forResource: "g16-oracle-parity", withExtension: "json", subdirectory: "Vectors"))
    let data = try Data(contentsOf: url)
    let root = try #require(try JSONSerialization.jsonObject(with: data) as? [String: Any])
    let sections = try #require(root["sections"] as? [String: Any])
    return try #require(sections[section] as? [[String: Any]])
}

/// The case name, used in every failure message.
func g16Name(_ c: [String: Any]) -> String {
    c["name"] as? String ?? "<unnamed>"
}

/// Serialises a JSON-compatible value with sorted keys, so two structures
/// compare as text in a stable order.
func g16Canonical(_ value: Any) -> String {
    guard let data = try? JSONSerialization.data(
        withJSONObject: value, options: [.fragmentsAllowed, .sortedKeys]) else {
        return "<not JSON-serialisable>"
    }
    return String(decoding: data, as: UTF8.self)
}

/// Compares two canonical texts by their UTF-8 bytes. Swift String == would
/// apply canonical equivalence, which this check must not do.
func g16Same(_ a: String, _ b: String) -> Bool {
    a.utf8.elementsEqual(b.utf8)
}

/// Builds a String from scalars without Character segmentation.
func g16String(_ scalars: some Collection<Unicode.Scalar>) -> String {
    var view = String.UnicodeScalarView()
    view.append(contentsOf: scalars)
    return String(view)
}

/// The scalars in [start, end) as text, or a marker when the range is not
/// inside `scalars`. The marker keeps a bad span from trapping the test run.
func g16Slice(_ scalars: [Unicode.Scalar], _ start: Int, _ end: Int) -> String {
    guard start >= 0, start <= end, end <= scalars.count else { return "<span outside source>" }
    return g16String(scalars[start..<end])
}

/// Shortens a long canonical text for a failure message.
func g16Excerpt(_ s: String) -> String {
    s.utf8.count > 300 ? String(decoding: s.utf8.prefix(300), as: UTF8.self) + "..." : s
}

/// Records a mismatch that names the section and the case.
func g16Check(_ section: String, _ name: String, actual: Any, expected: Any) {
    let a = g16Canonical(actual)
    let e = g16Canonical(expected)
    #expect(g16Same(a, e), "G-16 \(section) case \(name): actual \(g16Excerpt(a)) expected \(g16Excerpt(e))")
}

/// Records a vector case whose JSON shape does not match what the check reads.
func g16Malformed(_ section: String, _ name: String) {
    Issue.record("G-16 \(section) case \(name): vector case does not match the expected JSON shape")
}

// MARK: - Trailer projection (trailer, entity_non_name)

/// Runs `projectIntentTrailer` on each case and compares the projected trailer
/// text and the accepted/rejected details against the vector.
func checkTrailerProjection(_ section: String) throws {
    for c in try g16Cases(section) {
        let name = g16Name(c)
        guard let input = c["input"] as? [String: String],
              let source = input["source"], let trailer = input["trailer"],
              let expected = c["expected"] as? [String: Any],
              let expectedProjected = expected["projected_trailer"],
              let expectedDetails = expected["details"] else {
            g16Malformed(section, name)
            continue
        }
        let result = projectIntentTrailer(scalars: Array(source.unicodeScalars), trailer: trailer)
        g16Check(section, name, actual: result.projected, expected: expectedProjected)
        g16Check(section, name, actual: result.projection, expected: expectedDetails)
    }
}
