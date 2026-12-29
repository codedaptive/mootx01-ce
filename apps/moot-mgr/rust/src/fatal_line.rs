//! fatal_line.rs — the one line the moot-mgr binary prints when it stops on an error.
//!
//! Every fatal line is
//!     `moot-mgr: <context>: <detail>`
//! where `detail` is the error's Display form with every known private path replaced by
//! [`REDACTED_PATH`]. The same line goes to stderr and, on Windows, to the Event Log through
//! `platform_log::report_fatal`, whose own pass redacts words, not whole paths: without this
//! pass the middle words of a path that contains spaces would reach the Event Log.
//!
//! Redaction is a known-string replace, never a guess at what a path looks like. The caller
//! names the paths (the config's `private_paths`), collected before the config moves into the
//! manager or host. Each known path yields three kinds of form:
//!
//! - **The path and its ancestors.** Every prefix of the path that ends just before a `/` or
//!   `\` is an ancestor, kept only if it holds a character that is not a separator and does
//!   not end with `:` (so "", "/", "\" and a drive root such as "C:" are never forms). An
//!   error about a file that cannot be created names the first ancestor that blocks it, not
//!   the file: the Swift port's store-open failure (a Foundation CocoaError) prints
//!   `NSFilePath=<the blocking folder>`, so the full path alone would leave that folder in
//!   the line.
//! - **Debug escapes.** The path and each kept ancestor are matched as written and
//!   Debug-escaped one, two and three times. The errors that reach a fatal line format paths
//!   with `{:?}` at their source (PersistenceKit's sqlite.rs and EstateEncryption, and this
//!   crate's new_estate_posture/obtain_directory_key.rs), and a reason built that way can be nested inside another
//!   `{:?}` (`ManagerError::from(StorageError)` adds one layer): on Windows each layer doubles
//!   every backslash, so the plain path no longer matches. Three layers cover the deepest
//!   nesting a fatal line carries today.
//! - **Quoted last components.** For the path and each kept ancestor, the text after its final
//!   separator inside curly quotes (U+201C, U+201D), as Foundation quotes a single folder or
//!   file name ("The file “Vault” couldn’t be saved in the folder “q”"). An empty component
//!   or one ending with `:` is skipped. The quotes are replaced along with the name.
//!
//! A form made only of `.` and `..` components and separators (".", "..", "./..") is never
//! a form, and neither is a quoted component that is "." or "..": such text names no private
//! folder, and replacing it would rewrite every "." in an ordinary sentence. A relative store
//! path such as `./x/../Vault/stats.sqlite` still yields its other forms ("./x", "./x/..",
//! "./x/../Vault" and the path itself).
//!
//! Forms are compared, deduplicated and ordered by their UTF-8 bytes: `String` equality and
//! ordering in Rust are bytewise, so an NFC and an NFD spelling of the same name (`é` as one
//! scalar, or as `e` plus a combining accent) stay two forms and both are replaced. The Swift
//! port keys on `Array(s.utf8)` for the same reason, because Swift `String` comparison treats
//! the two spellings as equal.
//!
//! Rust's std io errors print no path today; the rule is the Swift port's, kept identical here
//! so both ports redact the same text the same way. Replacing an unrelated string that happens
//! to share an ancestor or a component name is accepted: it errs toward hiding text.
//!
//! `fatal_line` is declared here; `REDACTED_PATH` and `redact_known_paths` live in their own
//! files under `fatal_line/`, re-exported so both are reachable as `crate::fatal_line::X`.

mod redact_known_paths;
mod redacted_path;

pub use redact_known_paths::redact_known_paths;
pub use redacted_path::REDACTED_PATH;

/// The fatal line for an error the binary stops on:
/// `moot-mgr: {context}: {detail with known paths redacted}`.
///
/// `context` names the step that failed ("cannot open store", "command failed",
/// "cannot start resident host"); `detail` is the error's Display form; `paths` are the
/// private paths to redact (see [`redact_known_paths`]).
pub fn fatal_line(context: &str, detail: &str, paths: &[String]) -> String {
    format!("moot-mgr: {context}: {}", redact_known_paths(detail, paths))
}
