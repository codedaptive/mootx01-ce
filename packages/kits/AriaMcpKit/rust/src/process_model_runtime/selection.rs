use std::path::Path;

#[derive(Clone,Copy)]
pub(super) struct Selection<'a> {
    pub(super) selector:&'a Path,
    pub(super) threshold_mode:Option<fact_extraction_kit::FactRouterThresholdMode>,
    pub(super) quality_levels:&'a std::collections::BTreeMap<String,u8>,
    pub(super) judge:Option<&'a Path>,
}
