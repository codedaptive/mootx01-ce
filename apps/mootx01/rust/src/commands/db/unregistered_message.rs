/// The refusal for a name the catalog does not register. Every `db` command that
/// takes a registered name prints this text.
pub(super) fn unregistered_message(name: &str) -> String {
    format!("no estate named '{name}' is registered. Run `mootx01 db list`.")
}
