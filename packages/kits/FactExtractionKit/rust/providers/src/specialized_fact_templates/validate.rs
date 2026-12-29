use fact_extraction_kit::{FactExtractionError,ShapedFactRequest};
use std::collections::BTreeSet;

use super::choices::choices;

pub fn validate(request:&ShapedFactRequest)->Result<(),FactExtractionError> {
    let unique=request.template_ids.as_deref().unwrap_or(&[]).iter().collect::<BTreeSet<_>>();
    if unique.len()!=request.template_ids.as_deref().unwrap_or(&[]).len() || request.template_ids.as_deref().unwrap_or(&[]).iter().any(|id|!choices().iter().any(|c|c.template_id==*id)) {
        return Err(FactExtractionError::InvalidRequest("unknown or duplicated specialized template".into()));
    }
    Ok(())
}
