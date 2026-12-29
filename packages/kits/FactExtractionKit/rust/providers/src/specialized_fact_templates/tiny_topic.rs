use fact_extraction_kit::ShapedFactRequest;

use super::topic::topic;

/// NuExtract1.5 has no instruction section in its trained envelope. Express
/// selected subtypes in schema field names, keeping the distinct relation first.
pub fn tiny_topic(request:&ShapedFactRequest,predicate:&str)->String {
    let base=topic(request,predicate);
    let ids=request.template_ids.as_deref().unwrap_or(&[]);
    if ids.is_empty(){base}else{format!("{base} ({})",ids.join(", "))}
}
