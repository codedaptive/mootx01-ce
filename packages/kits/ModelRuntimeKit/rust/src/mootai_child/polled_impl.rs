use super::{is_no_such_child, Polled};

impl Polled {
    /// Classify the result of a `Child::try_wait`.
    pub(super) fn of(polled: std::io::Result<Option<std::process::ExitStatus>>) -> Self {
        match polled {
            Ok(Some(_)) => Self::Exited,
            Ok(None) => Self::Running,
            Err(error) if is_no_such_child(&error) => Self::Exited,
            Err(error) => Self::Failed(error),
        }
    }
}
