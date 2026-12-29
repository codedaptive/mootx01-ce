#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Row { Pending, Claimed, Done, None, AnyFingerprint, QueueOpenFailure, QueueReadFailure }

macro_rules! cases {
    ($($name:ident => $row:expr),+ $(,)?) => {
        $(#[test] fn $name() { provider_train_owed($row); })+
    };
}
pub(crate) use cases;
