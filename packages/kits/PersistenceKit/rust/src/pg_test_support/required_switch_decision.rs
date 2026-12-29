/// What a live test does before it touches a server.
#[derive(Debug, PartialEq, Eq)]
pub enum RequiredSwitchDecision {
    /// A server URL is named: run against it.
    Run(String),
    /// No URL, and the required flag is "1": the test fails.
    Fail,
    /// No URL, and the flag does not demand a server: record a skip.
    Skip,
}
