// The new-form `scope_json` for a stored scope text.

use genius_locus_kit::GrantScope;
use serde_json::Value;

use super::legacy_swift_case::legacy_swift_case;

/// The new-form `scope_json` for `text`: `text` itself when it already is the
/// new form, the conversion of a legacy Swift form, or `None`.
pub fn converted_scope(text: &str) -> Option<String> {
    if serde_json::from_str::<GrantScope>(text).is_ok() {
        return Some(text.to_string());
    }
    let (case, payload) = legacy_swift_case(text)?;
    let field = |key: &str| payload.get(key).and_then(Value::as_str).map(str::to_string);
    let scope = match case.as_str() {
        "wholeEstate" => GrantScope::WholeEstate,
        "wing" => GrantScope::Wing(field("_0")?),
        "room" => GrantScope::Room(field("_0")?),
        "latticeSubtree" => GrantScope::LatticeSubtree { udc_code: field("udcCode")? },
        // Swift wrote `uuidString`, uppercase hyphenated; the new form is the
        // lowercase spelling, which the strict reader checks.
        "singleRow" => serde_json::from_value(serde_json::json!({
            "type": "singleRow", "id": field("_0")?.to_lowercase(),
        })).ok()?,
        _ => return None,
    };
    serde_json::to_string(&scope).ok()
}
