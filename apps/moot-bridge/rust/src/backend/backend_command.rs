/// A backend launch command parsed from its config string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendCommand {
    /// `NAME=value` pairs from the leading words, in order. Passed to the child as
    /// written, so a repeated name leaves the last value in the child's environment.
    pub env: Vec<(String, String)>,
    /// The executable: the first word that is not an environment assignment.
    pub program: String,
    /// Every word after the program, verbatim. A later `NAME=value` word is an
    /// argument, not an assignment.
    pub args: Vec<String>,
}
