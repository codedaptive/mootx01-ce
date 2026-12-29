// unconverted_wire_form_fix_it.rs — the fix-it text an `UnconvertedWireForm` refusal carries.

use uuid::Uuid;

/// The fix-it an `UnconvertedWireForm` refusal carries: it names the grant,
/// says `mootx01 upgrade` cannot convert it, and tells the owner to re-issue
/// it. Revoking first matters: `GrantStore::active` decodes every unrevoked
/// row, so the unreadable row keeps refusing until it is revoked (`revoke`
/// reads no column, so it works on this row). The same text in both ports
/// (Swift `GrantWireForm.unconvertedFixIt(id:column:)`), pinned by
/// `Tests/Conformance/grant_wire_form_vectors.json`. The id prints in
/// lowercase hyphenated form, as `Uuid` displays.
pub fn unconverted_wire_form_fix_it(id: &Uuid, column: &str) -> String {
    format!(
        "grant {id}: grants.{column} holds a wire form from before estate format 1.17 that \
         `mootx01 upgrade` cannot convert, because this estate is already at format 1.17; \
         the estate owner must re-issue it: revoke grant {id} and issue a new grant in its place"
    )
}
