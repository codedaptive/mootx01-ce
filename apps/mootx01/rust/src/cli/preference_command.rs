//! `PreferenceCommand`: the `mootx01 preference` subcommands.

/// `mootx01 preference` subcommands. Every variant carries `--db`: a
/// registered estate name or `<dir>/<name>` for a transient estate; `None`
/// means the catalog's active estate. `key` and `value` stay strings here —
/// the command decodes them against `EstatePreferenceKey` /
/// `EstatePreferenceValue` so the refusal message can name the offending text.
#[derive(Debug, Clone, PartialEq)]
pub enum PreferenceCommand {
    /// Print every preference key with its current value, in declaration order.
    List { db: Option<String> },
    /// Print one preference's current value.
    Get { key: String, db: Option<String> },
    /// Write `on` or `off` under one preference key and print the read-back.
    Set { key: String, value: String, db: Option<String> },
}
