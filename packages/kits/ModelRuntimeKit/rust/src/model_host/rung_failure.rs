#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RungFailure<E> {
    Absent(E),
    Refused(E),
    Failed(E),
    Asset(E),
}
