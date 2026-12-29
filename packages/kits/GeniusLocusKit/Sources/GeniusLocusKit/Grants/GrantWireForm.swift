import Foundation

/// The wire form of the grants table's `scope_json` and `lifetime_json`
/// columns, the one form both ports write and read
/// (GENIUSLOCUSKIT_SPEC I-9d):
///
///     {"type":"wholeEstate"}
///     {"type":"wing","name":"…"}          {"type":"room","name":"…"}
///     {"type":"latticeSubtree","udc_code":"…"}
///     {"type":"singleRow","id":"<lowercase hyphenated UUID>"}
///     {"type":"permanent"}
///     {"type":"until","deadline":"YYYY-MM-DDTHH:MM:SS.fffZ"}
///     {"type":"decayWindow","seconds":N}
///
/// The writer (`GrantWireForm+Writer.swift`) produces the exact bytes the Rust port's serde writer
/// produces: keys in the order above, no whitespace, strings escaped as
/// serde_json escapes them. `JSONEncoder` is not used for the column because
/// it does not fix key order and escapes `/`. The shared vectors in
/// `Tests/Conformance/grant_wire_form_vectors.json` pin the bytes in both
/// ports.
///
/// The `until` deadline is ISO-8601 UTC text at millisecond precision, printed
/// and read by the PersistenceKit timestamp codec (`ISO8601`), the fleet's date
/// form. It is never a number, because the two ports count seconds from
/// different epochs (2001 in Swift, 1970 in Rust). The deadline is
/// the instant the codec reads back, so a grant issued at
/// `Grant.storedInstant(deadline)` signs exactly what a store round trip
/// returns.
///
/// The reader is strict: an unknown key, a missing payload, a non-canonical
/// deadline or UUID, or an unknown tag does not decode. A form written before
/// estate format 1.17 (the synthesized Swift form `{"until":{"_0":…}}`, or the
/// Rust form with a numeric deadline) is refused with
/// `GrantError.legacyWireForm`, whose fix-it names `mootx01 upgrade`; the
/// store turns that into `GrantError.unconvertedWireForm` on an estate already
/// stamped 1.17, where upgrade has nothing left to run. Converting those forms
/// belongs to the 1.16 → 1.17 hop, not to this library.
package enum GrantWireForm {

    /// The fix-it a `legacyWireForm` refusal carries. The same text in both
    /// ports (Rust `legacy_wire_form_fix_it`), pinned by the shared vectors.
    package static func legacyFixIt(column: String) -> String {
        "grants.\(column) holds a grant written before estate format 1.17; run `mootx01 upgrade` to convert it"
    }

    /// The fix-it an `unconvertedWireForm` refusal carries: it names the
    /// grant, says `mootx01 upgrade` cannot convert it, and tells the owner to
    /// re-issue it. Revoking first matters: `GrantStore.active()` decodes every
    /// unrevoked row, so the unreadable row keeps refusing until it is revoked
    /// (`revoke` reads no column, so it works on this row). The same text in
    /// both ports (Rust `unconverted_wire_form_fix_it`), pinned by the shared
    /// vectors. The id prints lowercase, as Rust's `Uuid` displays; Swift's
    /// `uuidString` is uppercase.
    package static func unconvertedFixIt(id: UUID, column: String) -> String {
        let grant = id.uuidString.lowercased()
        return "grant \(grant): grants.\(column) holds a wire form from before estate format 1.17 that "
            + "`mootx01 upgrade` cannot convert, because this estate is already at format 1.17; "
            + "the estate owner must re-issue it: revoke grant \(grant) and issue a new grant in its place"
    }
}
