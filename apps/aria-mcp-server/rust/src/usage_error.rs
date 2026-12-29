/// What a refused command line reports: the message and nothing else. The
/// caller prints it to stderr and exits `USAGE_EXIT`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageError(pub String);
