// MetalShaderDriftTests.swift
//
// Drift check between MetalKernel's embedded shader and the canonical Metal file.
//
// MetalKernel.shaderSource is a hand copy of
// docs/validation/substrate_math_performance/metal/glref-metal-hamming_nn.metal.
// PortableKernel-Metal.swift says the copy "is maintained by hand". The two texts are
// not byte-equal: the canonical file has a header comment, a reference-only kernel, and
// a reference-only constant. So this test compares top-level declarations rather than
// whole texts. For each text it extracts every top-level `constant` global, `struct`,
// `inline` helper, and `kernel void` function, found by paren and brace matching at
// depth 0. It removes // and block comments and collapses whitespace. Then it requires:
//   - the embedded declaration keys (kind and name) equal the canonical keys, except the
//     reference-only declarations in `referenceOnlyDeclarations`; and
//   - each embedded declaration's normalised text equals the canonical text for its key.
//
// Reference-only declarations are in the canonical file and deliberately absent from the
// embedded copy: `top_k_partial_kernel` and the `kMaxKPerThreadgroup` constant that only
// it uses. The comment above MetalKernel.shaderSource lists them. The exemption is
// checked against the canonical file on every run, so it cannot hide a rename or a
// removal there.
//
// The canonical file is found by walking up from this source file until an ancestor
// directory contains it. If none does, the drift test is disabled by its trait and
// reports as skipped; it never passes silently.
//
// Two tests guard the check itself. The extractor runs on an inline snippet, because an
// extractor that found nothing would make the drift check pass vacuously. The comparison
// runs on a one-token mutation of the embedded text, because a comparison that never
// reports a difference would also pass.

#if canImport(Metal)

import Foundation
import Testing
@testable import SubstrateKernel

// MARK: - Canonical file location

/// Repo-relative path of the canonical shader, from the repository root.
private let canonicalShaderRelativePath =
    "docs/validation/substrate_math_performance/metal/glref-metal-hamming_nn.metal"

/// URL of the canonical shader, found by walking up from this source file. Nil when no
/// ancestor directory contains it (for example a source tree copied without docs/).
private let canonicalShaderURL: URL? = {
    var directory = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
    while true {
        let candidate = directory.appendingPathComponent(canonicalShaderRelativePath)
        if FileManager.default.fileExists(atPath: candidate.path) {
            return candidate
        }
        let parent = directory.deletingLastPathComponent()
        if parent.path == directory.path {
            return nil
        }
        directory = parent
    }
}()

/// Declarations that the embedded copy deliberately omits. Each key is `kind name`, where
/// kind is `constant`, `struct`, `inline`, or `kernel`. Each must still exist in the
/// canonical file, which the drift check verifies.
private let referenceOnlyDeclarations: Set<String> = [
    "kernel top_k_partial_kernel",
    "constant kMaxKPerThreadgroup",
]

// MARK: - Extractor

/// One top-level declaration in a shader text.
private struct ShaderDeclaration: Equatable {
    /// Leading keyword: `constant`, `struct`, `inline`, or `kernel` (for `kernel void`).
    let kind: String
    let name: String
    /// Declaration text with comments removed and whitespace collapsed to single spaces.
    let normalisedText: String

    /// `kind name`, the key used to match declarations across the two texts.
    var key: String { "\(kind) \(name)" }
}

/// Stand-in text for a declaration whose braces never close. It is compared like any
/// other text, so it fails the drift check instead of being dropped.
private let unterminatedDeclarationText = "<unterminated declaration>"

/// Leading keywords of top-level declarations, each with the kind it reports. Every
/// keyword ends in a space, so `constant` does not match the start of a longer identifier.
private let topLevelKeywords: [(keyword: [UInt8], kind: String)] = [
    (Array("constant ".utf8), "constant"),
    (Array("struct ".utf8), "struct"),
    (Array("inline ".utf8), "inline"),
    (Array("kernel void ".utf8), "kernel"),
]

/// True for bytes that can appear in a C-style identifier.
private func isIdentifierByte(_ byte: UInt8) -> Bool {
    (byte >= 0x30 && byte <= 0x39)
        || (byte >= 0x41 && byte <= 0x5A)
        || (byte >= 0x61 && byte <= 0x7A)
        || byte == 0x5F
}

/// True for the ASCII whitespace bytes that appear between tokens.
private func isWhitespaceByte(_ byte: UInt8) -> Bool {
    byte == 0x20 || byte == 0x09 || byte == 0x0A || byte == 0x0D
}

/// Removes `//` line comments and `/* */` block comments. A block comment becomes one
/// space, so the tokens on either side stay separated.
private func stripShaderComments(_ source: String) -> String {
    let chars = Array(source)
    var out = ""
    out.reserveCapacity(source.count)
    var i = 0
    while i < chars.count {
        if chars[i] == "/", i + 1 < chars.count, chars[i + 1] == "/" {
            while i < chars.count, chars[i] != "\n" { i += 1 }
        } else if chars[i] == "/", i + 1 < chars.count, chars[i + 1] == "*" {
            i += 2
            while i + 1 < chars.count, !(chars[i] == "*" && chars[i + 1] == "/") { i += 1 }
            i += 2
            out.append(" ")
        } else {
            out.append(chars[i])
            i += 1
        }
    }
    return out
}

/// Collapses every run of whitespace to one space and trims both ends.
private func collapseWhitespace(_ text: String) -> String {
    text.split(whereSeparator: { $0.isWhitespace }).joined(separator: " ")
}

/// The top-level keyword that starts at `index`, if one does and it begins a token.
private func topLevelKeyword(at index: Int, in text: [UInt8]) -> (keyword: [UInt8], kind: String)? {
    guard index == 0 || !isIdentifierByte(text[index - 1]) else { return nil }
    for candidate in topLevelKeywords {
        let end = index + candidate.keyword.count
        if end <= text.count, text[index..<end].elementsEqual(candidate.keyword) {
            return candidate
        }
    }
    return nil
}

/// Index of the byte that ends the declaration starting at `start`, or nil if it never
/// ends. A declaration ends at a `;` outside all brackets, or at the `}` that closes its
/// outermost brace pair. A `struct` ends with `};`, so a `;` directly after that brace is
/// part of the declaration.
private func declarationEnd(from start: Int, in text: [UInt8]) -> Int? {
    let semicolon = UInt8(ascii: ";")
    var parens = 0
    var braces = 0
    var j = start
    while j < text.count {
        let byte = text[j]
        switch byte {
        case UInt8(ascii: "("):
            parens += 1
        case UInt8(ascii: ")"):
            parens -= 1
        case UInt8(ascii: "{"):
            braces += 1
        case UInt8(ascii: "}"):
            braces -= 1
            if braces == 0 && parens == 0 {
                var k = j + 1
                while k < text.count, isWhitespaceByte(text[k]) { k += 1 }
                if k < text.count, text[k] == semicolon { return k }
                return j
            }
        case semicolon where braces == 0 && parens == 0:
            return j
        default:
            break
        }
        j += 1
    }
    return nil
}

/// The name a top-level declaration introduces. For `struct`, the identifier after the
/// keyword. For functions, the identifier before the first `(`. For constants, the
/// identifier before the first `=`.
private func declaredName(kind: String, in text: [UInt8]) -> String {
    if kind == "struct" {
        // The slice starts with "struct "; the name follows the keyword.
        var k = "struct ".utf8.count
        var bytes: [UInt8] = []
        while k < text.count, isIdentifierByte(text[k]) {
            bytes.append(text[k])
            k += 1
        }
        return String(decoding: bytes, as: UTF8.self)
    }
    let openParen = UInt8(ascii: "(")
    let equals = UInt8(ascii: "=")
    let semicolon = UInt8(ascii: ";")
    guard let delimiter = text.firstIndex(where: { $0 == openParen || $0 == equals || $0 == semicolon }) else {
        return ""
    }
    var end = delimiter
    while end > 0, !isIdentifierByte(text[end - 1]) { end -= 1 }
    var start = end
    while start > 0, isIdentifierByte(text[start - 1]) { start -= 1 }
    return String(decoding: text[start..<end], as: UTF8.self)
}

/// Every top-level declaration in `source`, in order of appearance. A declaration nested
/// inside another (for example a kernel parameter qualified `constant`) is not top-level
/// and is not reported.
private func extractDeclarations(from source: String) -> [ShaderDeclaration] {
    let text = Array(stripShaderComments(source).utf8)
    var declarations: [ShaderDeclaration] = []
    var parens = 0
    var braces = 0
    var i = 0
    while i < text.count {
        if parens == 0 && braces == 0, let match = topLevelKeyword(at: i, in: text) {
            let end = declarationEnd(from: i, in: text)
            let slice = Array(text[i...(end ?? (text.count - 1))])
            let normalised = end == nil
                ? unterminatedDeclarationText
                : collapseWhitespace(String(decoding: slice, as: UTF8.self))
            declarations.append(ShaderDeclaration(
                kind: match.kind,
                name: declaredName(kind: match.kind, in: slice),
                normalisedText: normalised))
            guard let end else { break }
            i = end + 1
            continue
        }
        switch text[i] {
        case UInt8(ascii: "("):
            parens += 1
        case UInt8(ascii: ")"):
            parens -= 1
        case UInt8(ascii: "{"):
            braces += 1
        case UInt8(ascii: "}"):
            braces -= 1
        default:
            break
        }
        i += 1
    }
    return declarations
}

/// Index of the first character where the two strings differ. Nil when they are equal.
private func firstDifference(_ a: String, _ b: String) -> Int? {
    let ca = Array(a)
    let cb = Array(b)
    for index in 0..<min(ca.count, cb.count) where ca[index] != cb[index] {
        return index
    }
    return ca.count == cb.count ? nil : min(ca.count, cb.count)
}

/// Every way `embeddedText` differs from `canonicalText`, one message per discrepancy. An
/// empty list means the two agree. Reference-only declarations are exempt from the
/// embedded-key check, but each must exist in the canonical text.
private func driftDiscrepancies(embeddedText: String, canonicalText: String) -> [String] {
    let canonical = extractDeclarations(from: canonicalText)
    let embedded = extractDeclarations(from: embeddedText)
    var problems: [String] = []
    if canonical.isEmpty {
        problems.append("the canonical text contains no declarations")
    }
    if embedded.isEmpty {
        problems.append("the embedded text contains no declarations")
    }

    let canonicalKeys = Set(canonical.map(\.key))
    let embeddedKeys = Set(embedded.map(\.key))
    let expectedEmbeddedKeys = canonicalKeys.subtracting(referenceOnlyDeclarations)
    if embeddedKeys != expectedEmbeddedKeys {
        problems.append("embedded declarations \(embeddedKeys.sorted()) differ from canonical declarations minus reference-only \(expectedEmbeddedKeys.sorted())")
    }
    for key in referenceOnlyDeclarations.sorted() where !canonicalKeys.contains(key) {
        problems.append("reference-only declaration \(key) is missing from the canonical text; remove it from referenceOnlyDeclarations")
    }

    for declaration in embedded {
        // A key with no canonical counterpart is reported by the key check above.
        guard let reference = canonical.first(where: { $0.key == declaration.key }) else { continue }
        if declaration.normalisedText != reference.normalisedText {
            let index = firstDifference(declaration.normalisedText, reference.normalisedText) ?? -1
            problems.append("\(declaration.key): normalised text differs from canonical at character \(index) (embedded \(declaration.normalisedText.count) chars, canonical \(reference.normalisedText.count) chars)")
        }
    }
    return problems
}

// MARK: - Tests

/// A one-token change to the embedded shader, and the declaration key it must be reported
/// under.
fileprivate struct DriftMutation: Sendable, CustomTestStringConvertible {
    let original: String
    let mutated: String
    let key: String

    var testDescription: String { key }
}

@Suite("MetalKernel embedded shader matches the canonical Metal file")
struct MetalShaderDriftTests {

    @Test("declaration extractor finds top-level declarations and skips comments and nested keywords")
    func extractorSelfCheck() {
        let snippet = """
        // kernel void commented_out(
        constant uint kLimit = 4;
        struct Pair { uint a; };
        kernel void outer_kernel(constant uint &n [[buffer(0)]],  /* block (note) */
                                 device uint *out [[buffer(1)]])
        {
            if (n > 0) { out[0] = 1; }   // nested braces
        }
        inline uint helper() { return 0; }
        """
        let declarations = extractDeclarations(from: snippet)
        #expect(declarations.map(\.key) == ["constant kLimit", "struct Pair", "kernel outer_kernel", "inline helper"],
                "extractor found \(declarations.map(\.key))")
        #expect(declarations.first { $0.key == "kernel outer_kernel" }?.normalisedText
                    == "kernel void outer_kernel(constant uint &n [[buffer(0)]], device uint *out [[buffer(1)]]) { if (n > 0) { out[0] = 1; } }",
                "extractor must return the signature and the brace-matched body, comment-free and whitespace-collapsed")
        #expect(declarations.first { $0.key == "constant kLimit" }?.normalisedText == "constant uint kLimit = 4;")
        #expect(declarations.first { $0.key == "struct Pair" }?.normalisedText == "struct Pair { uint a; };")
    }

    @Test("drift comparison reports a one-token change under the declaration that holds it",
          arguments: [
            DriftMutation(original: "constant uint kBlockMask1 = 0x2;",
                          mutated: "constant uint kBlockMask1 = 0x3;",
                          key: "constant kBlockMask1"),
            DriftMutation(original: "popcount(a_hi ^ b_hi)",
                          mutated: "popcount(a_hi | b_hi)",
                          key: "inline hamming_block"),
            DriftMutation(original: "struct Fingerprint256 {",
                          mutated: "struct Fingerprint256 { uint pad;",
                          key: "struct Fingerprint256"),
          ])
    fileprivate func driftCheckDiscriminates(_ mutation: DriftMutation) throws {
        let embedded = MetalKernel.shaderSource
        try #require(embedded.contains(mutation.original),
                     "the embedded shader no longer contains \(mutation.original); update the mutation")
        let changed = embedded.replacingOccurrences(of: mutation.original, with: mutation.mutated)
        try #require(changed != embedded, "the mutation must change the text")

        // The reference-only declarations are absent when the embedded text is its own
        // reference, so only messages under the mutated key are counted.
        let messages = driftDiscrepancies(embeddedText: changed, canonicalText: embedded)
        let reported = messages.filter { $0.hasPrefix(mutation.key + ":") }
        #expect(reported.count == 1,
                "a change inside \(mutation.key) must produce exactly one discrepancy under that key; got \(messages)")
    }

    @Test("every declaration in MetalKernel.shaderSource matches the canonical .metal file",
          .enabled(if: canonicalShaderURL != nil))
    func embeddedShaderMatchesCanonical() throws {
        let url = try #require(canonicalShaderURL)
        let canonicalText = try String(contentsOf: url, encoding: .utf8)
        let problems = driftDiscrepancies(embeddedText: MetalKernel.shaderSource, canonicalText: canonicalText)
        #expect(problems.isEmpty, "shader drift against \(url.path): \(problems.joined(separator: "; "))")
    }
}

#endif
