//! Row and received-fact field readers shared by the receiver's checks.

use crate::derivations::{DerivationResult, DerivationSourceSnapshot};
use persistence_kit::{Column, StoragePredicate, StorageRow, TypedValue};

pub(super) fn eq(table: &str, column: &str, value: &str) -> StoragePredicate {
    StoragePredicate::Eq(Column::new(table,column),TypedValue::Text(value.into()))
}
pub(super) fn text<'a>(row: &'a StorageRow, field: &str) -> Option<&'a str> {
    match row.get(field) { Some(TypedValue::Text(value)) => Some(value), _ => None }
}
pub(super) fn number(row: &StorageRow, field: &str) -> Option<i64> {
    match row.get(field) { Some(TypedValue::Int(value) | TypedValue::Bitmap(value)) => Some(*value), _ => None }
}
pub(super) fn fact_string<'a>(fact: &'a serde_json::Value, field: &str) -> Option<&'a str> { fact.get(field)?.as_str() }
/// The text keys a received fact must carry as strings. Every other key is
/// optional; `filedAt` is also required, as a number.
pub(super) const REQUIRED_FACT_TEXT_KEYS: [&str; 5] = ["id", "subject", "predicate", "object", "sourceDrawerID"];
/// A fact bitmap. An absent key reads as 0, so a fact without the key is read
/// as a zero bitmap. A present key of another kind is refused by the receive
/// scan before this runs.
pub(super) fn fact_bitmap(fact: &serde_json::Value, field: &str) -> Option<i64> {
    match fact.get(field) { None => Some(0), Some(value) => value.as_i64() }
}
/// The assertion kind raw (operational bits 4-6). Raws 4-7 are reserved and
/// read as asserted (0). 3 is contradicted.
pub(super) fn swift_assertion_raw(operational: i64) -> i64 {
    let raw = (operational >> 4) & 7;
    if raw > 3 { 0 } else { raw }
}
/// The first required key that `fact` lacks (or holds as another kind; the
/// receive scan refuses a wrong kind first), or `None`. A missing key is
/// refused rather than read as "" or 0, as a loose `Value` read would take it.
/// The artifact check and the fact read both apply this.
pub(super) fn missing_required_fact_key(fact: &serde_json::Value) -> Option<&'static str> {
    REQUIRED_FACT_TEXT_KEYS.into_iter().find(|key| fact_string(fact, key).is_none())
        .or_else(|| fact.get("filedAt").and_then(|v| v.as_f64()).is_none().then_some("filedAt"))
}
/// A transferred fact is grounded in the source and declared by the result:
/// its evidence bytes are the quote, its Unicode-scalar offsets name the same
/// span, and it carries an extraction schema and the extractor model and
/// version the result's package names (`model@version`). These are fields an
/// identity refresh writes onto a row this device holds, so none is taken
/// unchecked. It also requires a numeric `filedAt` (reference-date seconds),
/// so a fact without one is invalid rather than a result that waits here.
pub(super) fn fact_evidence(fact: &serde_json::Value, source: &DerivationSourceSnapshot, result: &DerivationResult) -> bool {
    if fact.get("filedAt").and_then(|v|v.as_f64()).is_none() { return false; }
    let (Some(id),Some(digest),Some(quote),Some(start),Some(end)) =
        (fact_string(fact,"sourceDrawerID"),fact_string(fact,"sourceDigest"),
         fact_string(fact,"evidenceQuote"),fact.get("evidenceStartUTF8Byte").and_then(|v|v.as_u64()),
         fact.get("evidenceEndUTF8Byte").and_then(|v|v.as_u64())) else { return false; };
    let declared = fact_string(fact,"extractionSchemaVersion").is_some_and(|schema|!schema.is_empty())
        && format!("{}@{}",fact_string(fact,"extractorModelID").unwrap_or(""),
            fact_string(fact,"extractorModelVersion").unwrap_or("")) == result.package_id;
    if !(declared && id == source.revision.source_id && digest == source.revision.content_digest &&
        end > start && (end as usize) <= source.text.len() &&
        source.text.as_bytes().get(start as usize..end as usize) == Some(quote.as_bytes())) { return false; }
    // The quote matched, so both byte offsets sit on scalar boundaries.
    let scalar_start = source.text[..start as usize].chars().count() as i64;
    fact.get("evidenceStart").and_then(|v|v.as_i64()) == Some(scalar_start)
        && fact.get("evidenceEnd").and_then(|v|v.as_i64()) == Some(scalar_start + quote.chars().count() as i64)
}
