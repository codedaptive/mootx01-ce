// brain/fact_qualification_workflow/qualification_route.rs — what routing one
// chunk through optional qualification produced.

use fact_extraction_kit::ShapedFactResult;

pub(crate) struct QualificationRoute {
    pub shaped_result: Option<ShapedFactResult>,
    pub excluded_shape_ids: Vec<String>,
    pub qualification_work_key: Option<String>,
    pub filtered_negative: bool,
    pub template_selection: Option<(String,crate::derivations::DerivationCoverage)>,
}
