#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnixListenStep {
    Bound,
    OwnerOnly,
    Listening,
}
