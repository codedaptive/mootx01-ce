/// What the data-retention phase decided to do. Factored out of
/// `remove_user_data` so the prompt/flag matrix is unit-testable without a
/// TTY or a real trash directory.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum DataDecision {
    /// Move the data directory to the platform trash.
    Trash,
    /// Leave the data in place; the &str is the printed reason.
    Leave(&'static str),
    /// The user was asked and did not type 'yes'.
    Aborted,
}
