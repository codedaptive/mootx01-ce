//! `ModelsCommand`: the `mootx01 models` subcommands.

/// `models` subcommands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelsCommand {
    /// Install the package `id`, or every default package when `id` is `None`
    /// (`--defaults`), from `manifest` (absent: the manifest shipped beside the
    /// binary) into the settings directory of the estate `db` selects.
    Install { id: Option<String>, manifest: Option<String>, db: Option<String> },
    OrtLibrary { path: String },
}
