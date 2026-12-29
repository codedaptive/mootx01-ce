use locus_kit::estate::Estate;

use super::FactsBackfillRan;
use crate::coordinator::GeniusLocusKitError;

pub(crate) fn write_facts_backfill(estate: &Estate, ran: &FactsBackfillRan) -> Result<usize, GeniusLocusKitError> {
    let fail = |step: &str, id: &str, e: locus_kit::error::LocusKitError| GeniusLocusKitError::UnderlyingEstateFailure {
        reason: format!("backfill_ssc_facts: {step} failed for {id}: {e}"),
    };
    let mut written = 0usize;
    for (id, facts) in &ran.facts {
        let owing = estate.drawer_by_id(id).map_err(|e| fail("drawer_by_id", id, e))?
            .is_some_and(|d| d.tombstoned_at.is_none() && d.ssc_facts.is_none());
        if !owing {
            continue;
        }
        estate.set_ssc_facts_at(id, Some(facts), ran.now_ms).map_err(|e| fail("set_ssc_facts_at", id, e))?;
        written += 1;
    }
    Ok(written)
}
