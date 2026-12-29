use super::non_empty::non_empty;
use super::DEFAULT_ADDED_BY;

/// The actor a vault import stores for a note whose frontmatter `addedBy` is
/// `frontmatter`: `fallback` when absent or empty, [`DEFAULT_ADDED_BY`] when it
/// names the JSON importer or the palace importer
/// (`locus_kit::vault_import_rule::OTHER_IMPORTERS`), and the frontmatter's
/// actor otherwise (p2 ruling R-V1 A). A drawer imported by one of those two
/// and exported to the vault carries that importer's actor in its frontmatter;
/// stored as it is, a re-imported copy would fall outside the vault-import rule
/// (`locus_kit::vault_import_rule::matches`), which keeps a vault drawer's text
/// on the device even when its vault-class bit is missing. Applied to the
/// drawer and to the tunnels a note's frontmatter actor reaches. Exact
/// comparison, as the rule compares.
pub(crate) fn imported_actor(frontmatter: Option<&String>, fallback: &str) -> String {
    match non_empty(frontmatter) {
        None => fallback.to_owned(),
        Some(actor) if locus_kit::vault_import_rule::OTHER_IMPORTERS.contains(&actor.as_str()) => DEFAULT_ADDED_BY.to_owned(),
        Some(actor) => actor,
    }
}
