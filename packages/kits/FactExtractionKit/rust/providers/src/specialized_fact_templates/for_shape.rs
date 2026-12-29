use fact_extraction_kit::{FactExtractionError,ShapedFactRequest};

use super::choices::choices;
use super::validate::validate;

/// Compatible selected subtypes share a union schema within one canonical shape.
/// Every selected subtype remains explicit. Broad mode is only used when no
/// focused selection was supplied; a focused receipt cannot authorize extra shapes.
pub fn for_shape(request:&ShapedFactRequest,shape:&str)->Result<Vec<ShapedFactRequest>,FactExtractionError> {
    validate(request)?;
    let ids=request.template_ids.as_deref().unwrap_or(&[]).iter().filter(|id|choices().iter().any(|c|c.template_id==**id&&c.authorized_shape_ids().iter().any(|s|s==shape))).cloned().collect::<Vec<_>>();
    if request.template_ids.as_ref().is_some_and(|selected| !selected.is_empty()) && ids.is_empty() {
        return Err(FactExtractionError::InvalidRequest(format!("shape {shape} has no receipt-authorized templates")));
    }
    let mut group=request.clone();group.shape_ids=vec![shape.into()];
    group.template_ids=if ids.is_empty(){None}else{Some(ids)};
    Ok(vec![group])
}
