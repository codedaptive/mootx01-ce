use fact_extraction_kit::ShapedFactRequest;

pub fn topic(_request:&ShapedFactRequest,predicate:&str)->String {
    // Output keys must stay short and stable. The selected subtypes are
    // instructions, not an arbitrarily long prefix the model must reproduce.
    crate::tiny_fact_template_adapter::native_fields(predicate).0.into()
}
