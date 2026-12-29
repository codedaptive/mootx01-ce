#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WalkFailure<E> {
    Refused(String),
    Failed(E),
    NoRung(String),
}
