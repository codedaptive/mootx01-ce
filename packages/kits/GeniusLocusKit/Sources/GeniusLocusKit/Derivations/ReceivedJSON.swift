import FactExtractionKit
import Foundation
import LatticeLib
import LocusKit

/// The receive entry point for derivation bytes another device wrote: a
/// result envelope (`derivation_results.envelope`) or an artifact a receiver
/// reads. Every refusal is a `DecodingError`, so
/// each receive site keeps its existing rejection path for bytes that do not
/// decode (GENIUSLOCUSKIT_SPEC § Transferred derivations and local
/// acceptance). Rules 1 to 7 run on the raw bytes, then the typed decode
/// runs:
///
/// 1. **UTF-8 JSON text only.**
///    `JSONDecoder` accepts text the JSON grammar refuses: a leading byte-order
///    mark, UTF-16 and UTF-32 text, and a comma before `}` or `]`. So bytes that
///    start with a BOM, hold a raw byte below 0x20 other than tab, line feed
///    and carriage return (every UTF-16 or UTF-32 JSON text holds a NUL), or
///    put a comma before a closer are refused. Number literals are not bounded
///    here, unlike `FactJSONKeys.wellFormed`, whose 17-digit bound would refuse
///    real Int64 bitmaps (template bits reach 62).
/// 2. **Every escape is valid.** `JSONDecoder` skips a value the type does not
///    name without reading its escapes, so the scan checks every string, key or
///    value: it may hold only `\"`, `\\`, `\/`, `\b`, `\f`, `\n`, `\r`, `\t`, or
///    `\u` with four hex digits. A surrogate escape must be a high one followed
///    by a low one, so an unpaired surrogate is refused wherever it sits.
/// 3. **No confusable scalar in any key.** A struct decode matches field names
///    with `String ==`, which treats canonically equivalent strings as equal,
///    so `JSONDecoder` reads `"work\u{212A}ey"` (Kelvin sign) as `workKey`. A
///    key holding one of `confusableKeyScalars` after unescaping is refused at
///    any position.
/// 4. **No non-ASCII key at a dictionary position.** A `[String: _]` field
///    compares keys with `String ==`, so the decode would keep only one of two
///    equivalent keys (precomposed and decomposed `é`). A key holding a scalar
///    above U+007F is refused inside an object at a position
///    `dictionaryPositions` lists for the document. Every other object keeps
///    exact-scalar keys, so a non-ASCII key in a struct position (the fixture's
///    `é` controls) passes.
/// 5. **Identifier and integer values.** At a position `identifierPositions`
///    lists, the value must be a string that is ASCII after unescaping, because
///    `String ==` treats a Kelvin-sign `K` (U+212A) as an ASCII `K`. At a
///    position `integerPositions` lists, the value must be an Int64 literal: no
///    fraction, no exponent (`JSONDecoder` reads `1.0` and `1e2` into an integer
///    field), no leading zero and no `-0`. A 19-digit bitmap inside the range
///    passes. Any other JSON kind at either position is refused too.
/// 6. **Text and number values.** At a position `textPositions` lists the value
///    must be a string, and at a position `numberPositions` lists it must be a
///    number literal; any other JSON kind, null included, is refused. The typed
///    decode reads a null `evidenceQuote` or `searchProjection` as "", so null
///    is refused here.
/// 7. **No repeated key.** `JSONDecoder` keeps a repeated key's first value,
///    so bytes in which any object names a key twice are refused. The scan is
///    `FactExtractionKit`'s `FactJSONKeys.hasDuplicate`: keys are unescaped and
///    as exact scalars, so `"\u0061"` and `"a"` are one key. A key the scan
///    cannot decode refuses the bytes too.
/// 8. The typed decode: `JSONDecoder` with its default strategies.
///
/// No Unicode tables: ASCII strings are their own normal form, and the
/// three confusable scalars are named, not derived.
enum ReceivedJSON {
    /// The received documents, each with its own positions: the envelope,
    /// the artifacts, and the two `coverage.reason` bodies (`ExclusionReason`,
    /// `DerivationCoverage`).
    enum Document: CaseIterable {
        case envelope, facts, canonicalFacts, latticeScore
        /// The `qualified-routing-v3:` body (`ReceivedRoutingBody`).
        case routingSelections
        /// The `template-selection-v1:` body (`ReceivedTemplateSelection`).
        case templateSelection
    }

    /// One step of a path from a document's root: an object key (unescaped)
    /// or an array index. In a position, `anyKey` matches every key of a
    /// dictionary and `anyIndex` every element of an array, so a position can
    /// name a field of every fact or a dictionary inside another one's values.
    enum Step: Hashable {
        case key(String), index(Int), anyKey, anyIndex
    }

    /// The scalars refused in any received key (rule 3). They are the only
    /// scalars whose canonical decomposition is all ASCII (KELVIN SIGN to `K`,
    /// GREEK QUESTION MARK to `;`, GREEK VARIA to the grave accent), so they are
    /// the only way a non-ASCII key equals an ASCII field name under `String ==`.
    /// They are named here, not derived: the no-Unicode-tables rule is waived for
    /// these three only. `ReceivedDuplicateKeyCrossPortTests` derives the set over
    /// every scalar and pins it.
    static let confusableKeyScalars: [Unicode.Scalar] = ["\u{212A}", "\u{037E}", "\u{1FEF}"]

    /// Refuses `data` under rules 1 to 7 for `document`.
    static func check(_ data: Data, as document: Document) throws {
        let positions = dictionaryPositions(document).map { Position(steps: $0, kind: .dictionary) }
            + identifierPositions(document).map { Position(steps: $0, kind: .identifier) }
            + integerPositions(document).map { Position(steps: $0, kind: .integer) }
            + textPositions(document).map { Position(steps: $0, kind: .text) }
            + numberPositions(document).map { Position(steps: $0, kind: .number) }
        if let reason = structuralRefusal([UInt8](data), positions: positions) {
            throw DecodingError.dataCorrupted(.init(codingPath: [], debugDescription: "received JSON \(reason)"))
        }
        guard !FactJSONKeys.hasDuplicate(data) else {
            throw DecodingError.dataCorrupted(.init(codingPath: [], debugDescription: "received JSON names a key twice"))
        }
    }

    /// Decodes received bytes: `check`, then `JSONDecoder` with its default
    /// strategies. Locally staged bytes need no check, because every local
    /// encoder (`DerivationIdentity.canonicalData`,
    /// `FactDerivationAdapter.factArtifactData`) is a `JSONEncoder`, which
    /// writes UTF-8 with no BOM, no trailing comma and each key once;
    /// envelopes go through it anyway, because the envelope column holds
    /// staged and synced rows alike.
    static func decode<T: ReceivedDocument>(_ type: T.Type, from data: Data) throws -> T {
        try check(data, as: T.receivedDocument)
        return try JSONDecoder().decode(type, from: data)
    }

    /// What a listed position holds: a dictionary (rule 4), an identifier or
    /// an integer (rule 5), text or a number (rule 6).
    enum Kind { case dictionary, identifier, integer, text, number }

    struct Position {
        let steps: [Step]
        let kind: Kind
    }
}
