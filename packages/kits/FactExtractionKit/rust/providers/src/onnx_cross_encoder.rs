use ort::session::Session;
use std::sync::Mutex;

mod cross_encoder_scorer_for_onnx_cross_encoder;
mod cross_encoder_session;
mod onnx_cross_encoder_impl;

pub(crate) use cross_encoder_session::cross_encoder_session;

pub struct OnnxCrossEncoder {
    session: Mutex<Session>,
}
