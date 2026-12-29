use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JudgeVitisai {
    pub(crate) experiment_features: Vec<String>,
    pub(crate) provider_options: BTreeMap<String, String>,
}
