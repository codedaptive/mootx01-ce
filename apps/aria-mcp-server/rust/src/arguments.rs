/// The two arguments the binary takes, plus `--help`. Anything else is a usage
/// error: this server has no other configuration on its command line.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Arguments {
    pub db: Option<String>,
    pub in_memory: bool,
    /// `--help` or `-h` was given: print the usage line and exit 0 without
    /// opening anything.
    pub help: bool,
}
