#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ImportTail {
    InReply,
    EnqueueOnly,
}
