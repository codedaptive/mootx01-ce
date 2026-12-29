use super::number_within_bounds::number_within_bounds;
use super::JSON_MAXIMUM_NESTING;
use serde_json::Value;

/// Whether `bytes` is text both ports' parsers read alike: valid UTF-8 with
/// no byte-order mark and no control byte but tab, line feed and carriage
/// return, no comma before a closing `}` or `]`, and containers nested at
/// most `JSON_MAXIMUM_NESTING` deep. Strings are skipped for the comma and
/// nesting rules, so their contents never count there. serde_json already
/// refuses all but the nesting limit; Foundation reads UTF-16 (whose NUL
/// bytes are valid UTF-8), a BOM and a trailing comma, so Swift's twin
/// (`FactJSONKeys.wellFormed`) is what makes the ports agree; every number
/// literal must keep the `JSON_NUMBER_*` bounds (`number_within_bounds`: 17
/// significant digits, 24 digit characters, 17 with an exponent, an exponent
/// of at most 4 characters, never a zero with an exponent, exponents within
/// ±300), because past them the
/// two parsers give different verdicts (Foundation reads `-1e400` as
/// -infinity and refuses 167-digit integers, `1e-1000`, long leading-zero
/// fractions and some long literals with an exponent that serde_json reads);
/// and the whole text must parse as a serde_json `Value` (Swift checks it
/// with `JSONSerialization`, whose accept or refuse verdict inside the bounds
/// matches), because Swift's struct decoder skips unknown fields' values
/// unchecked. The settings and package manifests
/// both ports read call it before any decoder: `config.json`
/// (`read_fact_config`), `judge_manifest.json` (`FactJudgeDefaults`, first in
/// the package load too), `selector_manifest.json`
/// (`selector_package_architecture`, which every selector path and status
/// read first, and `FactFinderPackage::load`) and `router_config.json`
/// (`FactRouterConfig::parse`).
pub fn json_is_well_formed(bytes: &[u8]) -> bool {
    if std::str::from_utf8(bytes).is_err()
        || bytes.starts_with(&[0xEF, 0xBB, 0xBF])
        || bytes.iter().any(|b| *b < 0x20 && !matches!(b, b'\t' | b'\n' | b'\r'))
    {
        return false;
    }
    let (mut depth, mut after_comma, mut index) = (0usize, false, 0usize);
    while index < bytes.len() {
        match bytes[index] {
            b'"' => {
                index += 1;
                while index < bytes.len() && bytes[index] != b'"' {
                    index += if bytes[index] == b'\\' { 2 } else { 1 };
                }
                after_comma = false;
            }
            b'{' | b'[' => {
                depth += 1;
                if depth > JSON_MAXIMUM_NESTING {
                    return false;
                }
                after_comma = false;
            }
            b'}' | b']' => {
                if after_comma {
                    return false;
                }
                depth = depth.saturating_sub(1);
            }
            b',' => after_comma = true,
            b' ' | b'\t' | b'\n' | b'\r' => {}
            b'-' | b'0'..=b'9' => {
                let (within, end) = number_within_bounds(bytes, index);
                if !within {
                    return false;
                }
                index = index.max(end.saturating_sub(1));
                after_comma = false;
            }
            _ => after_comma = false,
        }
        index += 1;
    }
    serde_json::from_slice::<Value>(bytes).is_ok()
}
