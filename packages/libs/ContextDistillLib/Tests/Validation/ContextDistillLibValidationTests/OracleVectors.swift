// OracleVectors.swift
// JSONL loader for versioned intent-span oracle vectors.
//
// Vectors/ inside the test target holds the four v22 beds (blind200, debug7,
// locomo, sample30) and the three v23.2 attributed beds (debug7, locomo, sample30).
// Package.swift declares them as .copy("Vectors") so
// they are accessible via Bundle.module at runtime.
//
// Row layout:
//   "original"   — raw source text; input to ContextShape.classify(_:)
//   "shape"      — expected ShapeDecision serialised as a JSON object
//   "drawer_id"  — opaque record identifier (used in failure messages only)
//   "candidate"  — always "intent-span" for these beds (not used by the classifier)
//   "event_time" — ISO timestamp of the record (not used by the classifier)
//
// Other fields (compact_core, selected_source_spans, selection_details, and so on)
// are read by later tests: SelectionLayerValidationTests.swift,
// AtomLayerValidationTests.swift and the full-row comparison in
// TestSupport+SharedConformance.swift. They stay in `rawJSON`, which the shape tests
// do not read.

import Foundation

/// A single row from a versioned intent-span oracle JSONL file.
///
/// `@unchecked Sendable` is safe here because the row is populated once from
/// a frozen JSONL file and is never mutated.  The `[String: Any]` fields use
/// Foundation types (NSString, NSNumber, NSArray, NSDictionary) which are all
/// immutable after construction from JSONSerialization.
public struct OracleRow: @unchecked Sendable {

    /// The raw source text to classify.  Corresponds to Python's `original`.
    public let original: String

    /// The expected ``ShapeDecision`` as a Foundation object graph, ready for
    /// ``JSONSerialization``.  Loaded directly from the JSONL row's "shape" key.
    public let shape: [String: Any]

    /// Opaque record identifier for failure-message context.
    public let drawerID: String

    /// The raw grammar-v1 enrichment trailer from the stored p2.3 rendering.
    /// May be an empty string when no trailer is present.
    /// Used by the full-row comparison (`assertFullRowMatch` in TestSupport+SharedConformance.swift)
    /// to construct the ``DistillationInput`` passed to ``ContextDistiller``.
    public let enrichmentTrailer: String

    /// Full raw JSON object for this row, kept as [String: Any] so that tests can
    /// read fields beyond those above (for example `enrichment_trailer` in
    /// SelectionLayerValidationTests.swift).
    public let rawJSON: [String: Any]
}

// MARK: - Loader

/// Loads all rows from the named oracle bed.
///
/// - Parameters:
///   - bed: One of "debug7", "sample30", "locomo", "blind200".
///   - converterSuffix: Resource suffix; defaults to the frozen v22 vectors.
/// - Returns: All rows in file order.  Blank lines at the end of the JSONL file
///   are silently skipped.
/// - Note: Crashes with a clear message if the resource file is missing or
///   contains malformed JSON.  Oracle files are frozen and must be valid.
public func loadOracleRows(
    bed: String,
    converterSuffix: String = "intent-span-v22"
) -> [OracleRow] {
    // Bundle.module is populated by the .copy("Vectors") resource declaration
    // in Package.swift.  The subdirectory argument must match the directory name
    // inside the test bundle, which SwiftPM sets to "Vectors".
    guard let url = Bundle.module.url(
        forResource: "\(bed)-\(converterSuffix)",
        withExtension: "jsonl",
        subdirectory: "Vectors"
    ) else {
        preconditionFailure(
            "OracleVectors: missing resource \(bed)-\(converterSuffix).jsonl — " +
            "check that Package.swift declares .copy(\"Vectors\") for the test target"
        )
    }

    let raw: String
    do {
        raw = try String(contentsOf: url, encoding: .utf8)
    } catch {
        preconditionFailure("OracleVectors: cannot read \(url): \(error)")
    }

    // Split on newlines.  The file ends with a trailing newline; filter blank lines.
    let jsonLines = raw.components(separatedBy: "\n").filter {
        !$0.trimmingCharacters(in: .whitespaces).isEmpty
    }

    return jsonLines.enumerated().map { (lineIndex, line) in
        guard let data = line.data(using: .utf8),
              let obj = try? JSONSerialization.jsonObject(with: data, options: []),
              let dict = obj as? [String: Any] else {
            preconditionFailure(
                "OracleVectors: malformed JSON at \(bed) line \(lineIndex + 1): \(line.prefix(80))"
            )
        }

        guard let original = dict["original"] as? String else {
            preconditionFailure(
                "OracleVectors: missing 'original' field at \(bed) line \(lineIndex + 1)"
            )
        }
        guard let shape = dict["shape"] as? [String: Any] else {
            preconditionFailure(
                "OracleVectors: missing or invalid 'shape' field at \(bed) line \(lineIndex + 1)"
            )
        }

        let drawerID = (dict["drawer_id"] as? String) ?? "<unknown>"
        // enrichment_trailer is "" when absent (matches Python split_enrichment semantics).
        let enrichmentTrailer = (dict["enrichment_trailer"] as? String) ?? ""

        return OracleRow(original: original, shape: shape, drawerID: drawerID,
                         enrichmentTrailer: enrichmentTrailer, rawJSON: dict)
    }
}

// MARK: - Canonical JSON helper

/// Encodes `obj` as canonical JSON: sorted keys, no extra whitespace.
///
/// Used by conformance tests to compare ``ShapeDecision.asDict()`` against the
/// expected shape from an oracle row, ignoring insertion-order differences in
/// Foundation dictionaries.
///
/// - Throws: When `obj` is not representable as JSON (should never happen for
///   values constructed from Int, String, and Array/Dictionary of those).
public func canonicalJSON(_ obj: [String: Any]) throws -> String {
    let data = try JSONSerialization.data(withJSONObject: obj, options: [.sortedKeys])
    guard let str = String(data: data, encoding: .utf8) else {
        throw JSONError.encoding
    }
    return str
}

enum JSONError: Error { case encoding }
