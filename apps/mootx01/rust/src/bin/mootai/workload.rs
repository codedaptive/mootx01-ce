//! `Workload`: one bench kind's parsed inputs.

pub(super) enum Workload {
    Encoder(Vec<String>),
    Pair(Vec<(String, String)>),
    Classifier(Option<model_runtime_kit::ModelPackageDescriptor>, Vec<model_runtime_kit::ClassificationRequest>),
    Nuextract(Vec<String>),
}
