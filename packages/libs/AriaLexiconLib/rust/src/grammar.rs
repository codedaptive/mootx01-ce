/// The grammar, stated. The contract every consumer composes.
pub const GRAMMAR: &str =
    "Every call is one verb applied to a noun, optionally constrained by adjectives.";

#[cfg(test)]
#[path = "grammar_tests.rs"]
mod tests;
