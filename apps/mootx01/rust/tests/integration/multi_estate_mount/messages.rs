//! Expected `--mount` refusal text shared by the `db` and `serve` pieces.

// MARK: - Expected text, byte for byte

/// § 5.17 refusal 3, unregistered value.
pub(super) fn refuse_unregistered_mount(name: &str) -> String {
    format!("mootx01 serve fatal: no estate named '{name}' is registered. Run `mootx01 db list`.\n")
}

/// The C1 row 3 text for `db mount`. Same words as `serve`'s row 3 but with the
/// `mootx01 serve fatal:` prefix absent, as `db` commands print no prefix.
pub(super) fn refuse_unregistered_mount_for_db(name: &str) -> String {
    format!("no estate named '{name}' is registered. Run `mootx01 db list`.\n")
}
