use super::*;
use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::{LoraRefusal, RuntimeFailure};
use std::error::Error;

#[test]
fn maps_step_failures() {
    let cases: Vec<(Box<dyn Error + Send + Sync>, FactExtractionError)> = vec![
        (Box::new(RuntimeFailure::DeadlineExceeded), FactExtractionError::TimedOut("shaped generation deadline elapsed".into())),
        (Box::new(LoraRefusal::AdapterNotInstalled { adapter: "contact-v1".into() }),
            FactExtractionError::Unavailable("adapter contact-v1 is not installed".into())),
        (Box::new(RuntimeFailure::InferenceFailed), FactExtractionError::InferenceFailed("inferenceFailed".into())),
    ];
    for (input, expected) in cases {
        assert_eq!(resident_step_failure(input), expected);
    }
}
