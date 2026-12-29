use crate::cross_encoder_v2_head::CrossEncoderV2Head;
use ort::session::Session;
use std::sync::Mutex;

mod cross_encoder_scorer_for_onnx_cross_encoder_v2;
mod onnx_cross_encoder_v2_impl;

pub struct OnnxCrossEncoderV2 {
    session: Mutex<Session>,
    head: CrossEncoderV2Head,
}
