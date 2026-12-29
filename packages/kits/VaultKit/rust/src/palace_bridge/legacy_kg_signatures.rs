use std::collections::HashSet;

use super::kg_triple_signature::kg_triple_signature;

/// The pre-import signatures of the stored facts that carry no foreign source
/// key, each signed over subject, predicate, object and `source_drawer_id`.
///
/// An import older than the identity columns filed a no-key palace triple
/// with the triple's own id in `source_drawer_id`, so a no-key triple is
/// looked up here by its id. Rows with a foreign key are left out: their
/// anchor is that key, and letting a key that happens to equal a triple id
/// match would suppress a distinct triple.
pub(super) fn legacy_kg_signatures(facts: &[locus_kit::kg_fact::KGFact]) -> HashSet<String> {
    facts
        .iter()
        .filter(|f| f.foreign_source_key.is_empty())
        .map(|f| kg_triple_signature(&f.subject, &f.predicate, &f.object, &f.source_drawer_id))
        .collect()
}
