// fact_query_coverage/exclusions_current.rs — whether the exclusions and
// template selections a result cites are the current qualifier's decisions.

use std::collections::BTreeSet;
use fact_extraction_kit::FactShapeCatalog;
use crate::brain::fact_qualification_derivation::FactQualificationDerivation;
use crate::derivations::{DerivationResult, WorkKey};

/// Whether every exclusion and template selection `result` cites is the
/// decision the current qualifier would make. `current_base` is the current
/// whole-source qualification work key, None when no qualifier is filtering.
/// - A whole clause is current when its digest is `current_base`'s.
/// - A scoped clause is current when its digest is the scoped work key derived
///   from `current_base`, its shapes and its one range (the key the qualifier
///   files that chunk decision under).
/// - A clause whose shapes the query does not ask for does not matter.
/// - Every selection must be the base key under that selection's
///   `template_selection_policy_revision`: routing under another qualifier is
///   stale whatever shapes the query asks for.
pub(crate) fn exclusions_current(result:&DerivationResult,shapes:&BTreeSet<String>,current_base:Option<&WorkKey>)->bool {
    let Some(reason)=&result.coverage.reason else { return true; };
    let Some(parsed)=crate::derivations::exclusion_reason::parse(reason) else { return false; };
    let (clauses,selections)=parsed.parts();
    let is=|digest:&str,work:Option<WorkKey>| work.and_then(|work|work.digest().ok()).as_deref()==Some(digest);
    for clause in clauses {
        if clause.shapes.iter().any(|id|FactShapeCatalog::shape(id).is_none()) { return false; }
        if clause.shapes.iter().all(|id|!shapes.contains(id)) { continue; }
        let expected=match clause.scope.as_deref() {
            None => current_base.cloned(),
            Some([scope]) => current_base.map(|base|FactQualificationDerivation::scoped_work_key(base.clone(),&clause.shapes,scope)),
            Some(_) => None,
        };
        if !is(&clause.digest,expected) { return false; }
    }
    selections.iter().all(|(digest,coverage)| is(digest,current_base.and_then(|base| {
        let mut work=base.clone();
        work.target_policy_revision=coverage.template_selection_policy_revision(&base.target_policy_revision)?;
        Some(work)
    })))
}
