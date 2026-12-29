/// A report that could not be written: the exit code and the diagnostic the
/// bench prints to stderr before exiting.
#[derive(Debug, PartialEq, Eq)]
pub struct WriteFailure {
    pub exit_code: i32,
    pub message: String,
}
