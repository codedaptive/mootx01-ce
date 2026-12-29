// codechi:test zit
use corpus_kit::encoder::EncoderError;

#[test]
fn deadline_contract_encoder_error_display() {
    assert_eq!(EncoderError::DeadlineExceeded("model: prediction".into()).to_string(),
        "encoder deadline exceeded: model: prediction");
    assert_eq!(EncoderError::ModelDead("model: prediction".into()).to_string(),
        "encoder model dead: model: prediction");
}
