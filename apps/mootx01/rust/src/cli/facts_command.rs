//! `FactsCommand`: the `mootx01 facts` subcommands.

/// `facts` subcommands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactsCommand {
    /// Print the fact confidence floor (`value` absent), or set it to `value`
    /// and print the read-back. `value` is kept as typed so a refusal quotes it.
    Floor { value: Option<String>, db: Option<String> },
}
