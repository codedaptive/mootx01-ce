/// Errors produced at chain-construction time; none are deferred to run time.
#[derive(Debug, PartialEq, Eq)]
pub enum V2CallChainError {
    DuplicateConcernName(String),
    DuplicateTransformPosition(i32),
    DuplicateIngressPosition(i32),
    DuplicateEgressPosition(i32),
}
