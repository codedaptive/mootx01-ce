// codechi:test rit
use corpus_kit::encoder::EncoderError;
use super::{is_dead_or_overrun, passes_through};

#[test]
fn deadline_contract_classifiers_use_variants_not_payload() {
    for error in [EncoderError::DeadlineExceeded("transient KernelError".into()),
                  EncoderError::ModelDead("transient KernelError".into())] {
        assert!(is_dead_or_overrun(&error));
        assert!(passes_through(&error));
    }
    for error in [EncoderError::InferenceFailed("transient KernelError".into()),
                  EncoderError::LoadFailed("transient KernelError".into()),
                  EncoderError::EngineRefused("transient KernelError".into()),
                  EncoderError::ModelUnavailable("transient KernelError".into()),
                  EncoderError::TokenizerMismatch { expected: "transient".into(), actual: "KernelError".into() }] {
        assert!(!is_dead_or_overrun(&error));
        assert!(!passes_through(&error));
    }
}
