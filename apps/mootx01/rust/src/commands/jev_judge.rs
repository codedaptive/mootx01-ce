//! commands/jev_judge.rs — `mootx01 jev-judge`: the optional cloud fact judge
//! (Jev, TypeSafe `jev-latest`), shaped like `recall-effort`. Its two settings
//! are rows of the estate's preferences table (`fact_judge_jev.switch`,
//! `fact_judge_jev.key`):
//!
//!   jev-judge                     print the setting: `jev_judge <on|off> (<origin>); key <set|not set>`
//!   jev-judge on|off              turn the judge on or off, print the line read back
//!   jev-judge --key-stdin         read the TypeSafe API key from standard input (one line), print the line
//!   jev-judge --clear-key         remove the key, print the line
//!   --allow-plaintext-key         store a key on an estate that keeps its preferences in clear
//!
//! Off by default: nothing leaves the machine until a key is set and the judge
//! is on. The key is read from standard input, never from the command line
//! (where the shell history and the process table would keep it), and no
//! output, refusal or log line ever shows it: a read shows only whether a key
//! is set. The key and turning the judge on are set only here, never through an
//! MCP tool. On an estate that stores its preferences in clear (a
//! plaintext estate, or PostgreSQL without row encryption) a key is refused
//! unless `--allow-plaintext-key` is given (benchmark estates opt
//! in). `--db <value>` selects the estate the way `preference` does.
//! Turning the judge off or clearing the key stops it at once in a running
//! server (the judge reads the key in force before each request); turning it on
//! takes effect when the server next builds its fact extractor. A refused change
//! prints the reason on stderr and exits 1 before the estate is opened.

mod render;
mod run;
mod unreadable;

pub use render::render;
pub use run::run;

#[cfg(test)]
mod tests;
