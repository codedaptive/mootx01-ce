// The packaged ONNX classifier through the product's resolver. The root
// declares this module only with the `cross-encoder` feature.

use std::path::PathBuf;

use corpus_kit::encoder::{CrossEncoderProfile, RerankDirective};
use genius_locus_kit::cross_encoder_stage::CrossEncoderStatus;
use genius_locus_kit::encoder_activation::ModelDirectoryResolving;

use super::open_estate;
use super::support::{ids, request, NOW, QUERY};

struct ScratchResolver(PathBuf);
impl ModelDirectoryResolving for ScratchResolver {
    fn model_dir_for(&self, model_id: &str) -> Option<PathBuf> {
        corpus_kit_providers::model_dir_for(model_id, &self.0)
    }
}

fn required_env(name: &str) -> PathBuf {
    std::env::var_os(name)
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("{name} must be set to run this ignored test"))
}

#[test]
#[ignore]
fn packaged_onnx_classifier_loads_once_and_applies() {
    let model_id = CrossEncoderProfile::minilm_l6().model_id;
    let package = required_env("MOOT_ONNX_ENCODER_ASSETS").join(&model_id);
    let vocab = package.join("vocab.txt");
    assert!(vocab.is_file(), "MOOT_ONNX_ENCODER_ASSETS set but {model_id}/vocab.txt absent");
    let graphs = package.join("MsMarcoMinilmL6CrossV1");
    assert!(graphs.is_dir(), "MOOT_ONNX_ENCODER_ASSETS set but {model_id}/MsMarcoMinilmL6CrossV1/ absent");
    required_env("ORT_DYLIB_PATH");
    let scratch = crate::scratch::ScratchDir::new("ce-packaged");
    let target = scratch.join("models").join(&model_id);
    let staged_graphs = target.join("MsMarcoMinilmL6CrossV1");
    std::fs::create_dir_all(&staged_graphs).unwrap();
    std::fs::copy(&vocab, target.join("vocab.txt")).unwrap();
    for entry in std::fs::read_dir(&graphs).unwrap() {
        let entry = entry.unwrap();
        std::fs::copy(entry.path(), staged_graphs.join(entry.file_name())).unwrap();
    }
    let (mut coord, h) = open_estate();
    coord.set_model_directory_resolver(Box::new(ScratchResolver(scratch.to_path_buf())));
    let first = coord
        .recall_scored(&h, request(20, Some(QUERY), None, Some(RerankDirective::apply(None))), NOW + 1000)
        .unwrap();
    let report = first.cross_encoder.as_ref().unwrap();
    assert_eq!(report.status, CrossEncoderStatus::Applied, "{report:?}");
    assert_eq!(report.backend.as_deref(), Some("onnx"));
    assert!(report.cold_load);
    assert_eq!(report.scored, report.head);
    assert_eq!(first.hits.len(), 20);
    let second = coord
        .recall_scored(&h, request(20, Some(QUERY), None, Some(RerankDirective::apply(None))), NOW + 1000)
        .unwrap();
    let r2 = second.cross_encoder.as_ref().unwrap();
    assert_eq!(r2.status, CrossEncoderStatus::Applied);
    assert!(!r2.cold_load);
    assert_eq!(ids(&second), ids(&first));
}
