#[derive(Debug)]
pub(super) enum JudgeLoadRefusal {
    TemplateLibrary(String),
    JudgeLoad(fact_extraction_kit::FactExtractionError),
}
