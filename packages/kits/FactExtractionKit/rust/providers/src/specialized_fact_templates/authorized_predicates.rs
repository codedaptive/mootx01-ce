use fact_extraction_kit::{FactExtractionError,ShapedFactRequest};
use std::collections::BTreeSet;
use crate::focused_template_router::TemplateChoice;

use super::choices::choices;
use super::validate::validate;

/// Primary and generic fallback scopes come from the same validated bank used
/// by routing. A model cannot add predicates merely because the family has them.
pub(crate) fn authorized_predicates(request:&ShapedFactRequest)->Result<BTreeSet<String>,FactExtractionError> {
    validate(request)?;
    let selected=request.template_ids.as_deref().unwrap_or(&[]);
    let shapes=if request.shape_ids.is_empty(){fact_extraction_kit::FactShapeCatalog::SHAPES.iter().map(|shape|shape.id.to_owned()).collect::<Vec<_>>()}else{request.shape_ids.clone()};
    let mut predicates=BTreeSet::new();
    for shape in shapes {
        let canonical=fact_extraction_kit::FactShapeCatalog::shape(&shape).ok_or_else(||FactExtractionError::InvalidRequest("unknown requested shape".into()))?;
        if selected.is_empty(){predicates.extend(canonical.predicates.iter().map(|p|(*p).to_owned()));continue;}
        let allowed=choices().iter().filter(|c|selected.contains(&c.template_id))
            .flat_map(TemplateChoice::authorized_predicate_ids).filter(|p|canonical.predicates.contains(&p.as_str())).collect::<BTreeSet<_>>();
        if allowed.is_empty(){return Err(FactExtractionError::InvalidRequest(format!("shape {shape} has no receipt-authorized template predicates")));}
        predicates.extend(allowed);
    }
    Ok(predicates)
}
