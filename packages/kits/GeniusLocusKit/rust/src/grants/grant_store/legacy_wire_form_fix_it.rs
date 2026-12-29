// legacy_wire_form_fix_it.rs — the fix-it text a `LegacyWireForm` refusal carries.

/// The fix-it a `LegacyWireForm` refusal carries. The same text in both ports
/// (Swift `GrantWireForm.legacyFixIt(column:)`), pinned by
/// `Tests/Conformance/grant_wire_form_vectors.json`.
pub fn legacy_wire_form_fix_it(column: &str) -> String {
    format!("grants.{column} holds a grant written before estate format 1.17; run `mootx01 upgrade` to convert it")
}
