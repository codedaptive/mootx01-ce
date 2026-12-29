use fact_extraction_kit_providers::tiny_extraction_operation::tiny_extraction_operation;
use model_runtime_kit::ModelHostLoaders;

use super::options::Options;
use super::register_product_backends::register_product_backends;

pub(super) fn loaders(options: &Options) -> ModelHostLoaders {
    let mut loaders = ModelHostLoaders::default();
    register_product_backends(&mut loaders);
    loaders.register_operation(tiny_extraction_operation(options.nuextract.clone()));
    if let Some(directory) = &options.span_encoder {
        loaders.span_encoders.insert(corpus_kit_providers::hosting::SPAN_ENCODER_MODEL_ID.into(),
            corpus_kit_providers::hosting::span_encoder_loader(directory.clone()));
    }
    if let Some(directory) = &options.minilm_span_encoder {
        let spec = corpus_kit::encoder::EncoderModelSpec::floor();
        loaders.span_encoders.insert(spec.model_id.clone(),
            corpus_kit_providers::hosting::span_encoder_loader_for(spec, directory.clone()));
    }
    if let Some(directory) = &options.pair_scorer {
        loaders.pair_scorers.insert(corpus_kit_providers::hosting::PAIR_SCORER_MODEL_ID.into(),
            corpus_kit_providers::hosting::pair_scorer_loader(directory.clone()));
    }
    loaders
}
