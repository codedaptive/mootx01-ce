/// The phase in which a hook error was contained.
#[derive(Debug, PartialEq, Eq)]
pub enum V2HookPhase {
    Transform,
    Ingress,
    Egress,
}
