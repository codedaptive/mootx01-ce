/// An error talking to a backend.
#[derive(Debug)]
pub enum BackendError {
    /// A command, process, or transport failure with its diagnostic text.
    Message(String),
    /// A reply drained through LF after exceeding the backend byte cap.
    ReplyTooLarge { backend_name: String },
}
