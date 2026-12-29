use std::path::PathBuf;
use std::sync::Arc;

use corpus_kit::encoder::{configured_encode_threads, EncoderModelSpec, DEFAULT_ENCODER_BATCH_SIZE};
use model_runtime_kit::{mootai_wire, HostedSpanEncoder, SpanEncoderLoader};

use super::{host_error, HostedEncoder};
use crate::placement_unit_of::placement_unit_of;
use crate::SpanEncoderFactory;

pub fn span_encoder_loader_for(spec: EncoderModelSpec, directory: PathBuf) -> SpanEncoderLoader {
    mootai_wire::span_encoder_loader(move |model, unit| {
        let encoder = SpanEncoderFactory::make_with_batch(&spec, &directory, DEFAULT_ENCODER_BATCH_SIZE,
            configured_encode_threads(), placement_unit_of(unit)).map_err(|error| host_error(model, error))?;
        Ok(Arc::new(HostedEncoder { model: model.into(), encoder }) as Arc<dyn HostedSpanEncoder>)
    })
}
