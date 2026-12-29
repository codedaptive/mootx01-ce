// ConfigJSONText.swift — the readability rule for config.json.
//
// A copy, not an import: FactExtractionKit depends on this library, so the rule
// cannot be imported back. The source copied is enum FactJSONKeys in
// packages/kits/FactExtractionKit/Sources/FactExtractionKit/FactFinderRouter.swift,
// and the Rust twin is the config_json module (rust/src/config_json.rs, with
// is_well_formed.rs and has_duplicate_keys.rs under rust/src/config_json/). This
// enum's checks sit in its extensions, ConfigJSONText+NumberWithinBounds.swift,
// ConfigJSONText+WellFormed.swift and ConfigJSONText+HasDuplicate.swift. The vectors
// in ConfigJSONTextTests are copies of the shipped router vectors. The copied vectors
// catch a change to this library's copies that alters a verdict on them. Nothing fails
// when the shipped rule in FactExtractionKit changes, so a change to that rule must be
// carried into both copies here, these ConfigJSONText files and the config_json module,
// by hand, in the same commit.

import Foundation

/// The readability rule for `config.json`: the text both ports read alike.
///
/// This enum mirrors `FactJSONKeys` in FactExtractionKit and the Rust `config_json`
/// module, line for line. It is internal on purpose: a public name here would be
/// ambiguous in any target that imports both this module and FactExtractionKit.
enum ConfigJSONText {

    /// The deepest container nesting a readable file may use. Past 64 levels the
    /// two parsers disagree: serde_json refuses nesting past 128 and Foundation
    /// reads deeper, so text nested deeper than this is refused outright rather
    /// than read by one parser and not the other. Rust: `MAXIMUM_NESTING`.
    static let maximumNesting = 64

    /// The number literals `wellFormed` accepts: at most `digits` significant
    /// digits (every digit from the first nonzero one, across the integer and the
    /// fraction); at most `length` digit characters in the integer and fraction
    /// together, leading zeros included (the sign and the decimal point are not
    /// digit characters); with an exponent, at most `digits` digit characters and an
    /// exponent of at most
    /// `exponentCharacters` characters with its sign, and a zero may not carry an
    /// exponent (`0e1`);
    /// and an exponent literal and an effective decimal exponent (the power of ten
    /// of the first nonzero digit) within ±`exponent`. The bounds were measured
    /// against Foundation and serde_json over generated sweeps of a few hundred
    /// thousand literals: inside them both parsers give the same accept or refuse
    /// verdict on every literal. The Rust twin states the same four numbers in
    /// rust/src/config_json.rs.
    static let numberBounds = (digits: 17, length: 24, exponent: 300, exponentCharacters: 4)

    /// The readability rule `Settings` applies to `config.json`: `wellFormed` and
    /// no repeated key (`hasDuplicate`). It answers about the text, not the shape,
    /// so a top-level array is readable; `Settings` decides separately what a
    /// non-object root means. Rust: `is_readable`.
    static func readable(_ data: Data) -> Bool {
        wellFormed(data) && !hasDuplicate(data)
    }
}
